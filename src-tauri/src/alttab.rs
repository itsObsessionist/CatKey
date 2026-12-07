//! Cat Key's own Alt+Tab (Windows): one compact row of your open windows' icons, in the
//! middle of the screen, like a Mac's, with a live peek of the window you're on above it
//! (Windows draws the peek itself, straight from the window: nothing is copied). Hold Alt and press Tab to walk along it (Shift+Tab
//! or the left arrow walks back), let go of Alt to switch; Esc puts it away.
//!
//! The keyboard hook only decides, in a few integer checks, whether a key belongs to the
//! row; everything else (the list, the icons, the window, the switch) happens on a thread
//! of its own, so a key never waits. If the hook isn't there, or the setting is off,
//! Windows' own Alt+Tab works as always.

use crate::switcher::SwitchItem;
use serde::Serialize;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

/// One icon's cell, the row's padding and the name under it, in CSS pixels.
const CELL: f64 = 76.0;
const PAD: f64 = 14.0;
const H: f64 = 124.0;
/// The peek of the window you're on, above the row: its room, and the gap over it.
const PEEK: f64 = 168.0;
const TOP: f64 = 12.0;
/// The peek Windows is drawing into the row's window right now (its handle), or 0.
static THUMB: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);

static APP: Mutex<Option<AppHandle>> = Mutex::new(None);
static ON: AtomicBool = AtomicBool::new(false);
/// The peek above the row, and the row as a sheet of glass (your settings).
static PEEK_ON: AtomicBool = AtomicBool::new(true);
static GLASS: AtomicBool = AtomicBool::new(false);
/// Whether Windows is blurring what's behind the row right now.
static GLASS_NOW: AtomicBool = AtomicBool::new(false);
/// A row is up (or about to be): Tab, the arrows, Esc and Alt's release are its keys.
static ACTIVE: AtomicBool = AtomicBool::new(false);
/// Keys whose press the row took: their release is the row's too (Tab, Esc, ←, →).
static TOOK: AtomicU32 = AtomicU32::new(0);
static TX: Mutex<Option<Sender<Msg>>> = Mutex::new(None);

enum Msg {
    Step(i32),
    /// A touchpad swipe (through its two shortcuts): a step with no Alt held, so the row
    /// switches by itself a moment after the last swipe.
    Swipe(i32),
    /// Three fingers on the trackpad: a step (the row comes up with the first), or (None)
    /// the fingers lifted.
    Pad(Option<i32>),
    Commit,
    Cancel,
    Pick(usize),
}

/// What the keyboard hook does with a key.
#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub enum Take {
    /// Not the row's.
    Pass,
    /// The row's: it goes no further.
    Swallow,
    /// Alt let go with the row up: the switch happens, and Windows must not take the lone
    /// Alt for "open the menu bar".
    AltUp,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct Row {
    items: Vec<Cell>,
    sel: usize,
    icons: HashMap<String, String>,
    peek: bool,
    glass: bool,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct Cell {
    id: String,
    app: String,
    title: String,
    icon: String,
    min: bool,
}

fn bit(vk: u8) -> u32 {
    match vk {
        0x09 => 1,
        0x1B => 2,
        0x25 => 4,
        0x27 => 8,
        _ => 0,
    }
}

fn send(m: Msg) {
    if let Ok(g) = TX.try_lock() {
        if let Some(tx) = g.as_ref() {
            let _ = tx.send(m);
        }
    }
}

/// From the keyboard hook, for every real key. `alt`, `shift`: held; `other`: Ctrl or the
/// Windows key is held too (then it isn't Alt+Tab).
pub fn key(vk: u8, down: bool, alt: bool, shift: bool, other: bool) -> Take {
    let b = bit(vk);
    if !down {
        if b != 0 && TOOK.fetch_and(!b, Ordering::SeqCst) & b != 0 {
            return Take::Swallow;
        }
        if matches!(vk, 0x12 | 0xA4 | 0xA5) && ACTIVE.load(Ordering::SeqCst) {
            send(Msg::Commit);
            return Take::AltUp;
        }
        return Take::Pass;
    }
    if !ON.load(Ordering::Relaxed) {
        return Take::Pass;
    }
    let active = ACTIVE.load(Ordering::SeqCst);
    let step = match vk {
        0x09 if alt && !other => Some(if shift { -1 } else { 1 }),
        0x25 if active => Some(-1),
        0x27 if active => Some(1),
        _ => None,
    };
    if let Some(step) = step {
        ACTIVE.store(true, Ordering::SeqCst);
        TOOK.fetch_or(b, Ordering::SeqCst);
        send(Msg::Step(step));
        return Take::Swallow;
    }
    if vk == 0x1B && active {
        TOOK.fetch_or(b, Ordering::SeqCst);
        send(Msg::Cancel);
        return Take::Swallow;
    }
    Take::Pass
}

/// Called once at start-up.
pub fn start(app: &AppHandle, on: bool, peek: bool, glass: bool) {
    PEEK_ON.store(peek, Ordering::SeqCst);
    GLASS.store(glass, Ordering::SeqCst);
    *APP.lock().unwrap() = Some(app.clone());
    let (tx, rx) = channel::<Msg>();
    *TX.lock().unwrap() = Some(tx);
    ON.store(on, Ordering::SeqCst);
    swipe_keys();
    let app = app.clone();
    std::thread::Builder::new()
        .name("catkey-alttab".into())
        .spawn(move || {
            if on {
                std::thread::sleep(Duration::from_secs(4));
                build(&app);
            }
            worker(app, rx);
        })
        .ok();
}

/// The two shortcuts a touchpad swipe can press (Windows' touchpad settings let a
/// three-finger swipe press a shortcut): Ctrl+Alt+Shift+F11 is the window before,
/// Ctrl+Alt+Shift+F12 the next one. Registered with Windows, so they work whoever types them.
fn swipe_keys() {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{RegisterHotKey, MOD_ALT, MOD_CONTROL, MOD_SHIFT};
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetMessageW, MSG, WM_HOTKEY};
    std::thread::Builder::new()
        .name("catkey-swipe".into())
        .spawn(|| unsafe {
            let mods = MOD_CONTROL | MOD_ALT | MOD_SHIFT;
            let a = RegisterHotKey(std::ptr::null_mut(), 1, mods, 0x7A) != 0;
            let b = RegisterHotKey(std::ptr::null_mut(), 2, mods, 0x7B) != 0;
            if !(a && b) {
                crate::log("alt+tab: another program has Ctrl+Alt+Shift+F11 or F12; a touchpad swipe can't use the row");
            }
            let mut m: MSG = std::mem::zeroed();
            while GetMessageW(&mut m, std::ptr::null_mut(), 0, 0) > 0 {
                if m.message == WM_HOTKEY && ON.load(Ordering::Relaxed) {
                    send(Msg::Swipe(if m.wParam == 1 { -1 } else { 1 }));
                }
            }
        })
        .ok();
}

/// The setting changed.
pub fn set_on(on: bool, peek: bool, glass: bool) {
    PEEK_ON.store(peek, Ordering::SeqCst);
    GLASS.store(glass, Ordering::SeqCst);
    if ON.swap(on, Ordering::SeqCst) != on {
        crate::log(if on { "alt+tab: Cat Key's own row" } else { "alt+tab: Windows' own" });
    }
    if !on && ACTIVE.load(Ordering::SeqCst) {
        send(Msg::Cancel);
    }
}

fn build(app: &AppHandle) -> Option<WebviewWindow> {
    if let Some(w) = app.get_webview_window("alttab") {
        return Some(w);
    }
    let b = WebviewWindowBuilder::new(app, "alttab", WebviewUrl::App("alttab.html".into()))
        .title("Switch apps")
        .inner_size(400.0, TOP + PEEK + H)
        .decorations(false)
        // See-through, so the row can be a sheet of glass (when it isn't, its page is solid).
        .transparent(true)
        .shadow(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .focused(false)
        .visible(false)
        .disable_drag_drop_handler();
    let w = b.build().map_err(|e| crate::log(&format!("alt+tab window: {e}"))).ok()?;
    crate::dock_drop::no_focus(&w);
    // The page loads before the first row arrives.
    std::thread::sleep(Duration::from_millis(350));
    crate::log("alt+tab: window ready");
    Some(w)
}

/// Ask Windows to blur what's behind the row (or to stop). False when it won't.
fn glass(w: &WebviewWindow, on: bool) -> bool {
    use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
    #[repr(C)]
    struct Accent {
        state: u32,
        flags: u32,
        colour: u32,
        animation: u32,
    }
    #[repr(C)]
    struct Attr {
        attr: u32,
        data: *mut Accent,
        size: usize,
    }
    type Set = unsafe extern "system" fn(windows_sys::Win32::Foundation::HWND, *mut Attr) -> i32;
    let Ok(h) = w.hwnd() else { return false };
    unsafe {
        let user: Vec<u16> = "user32.dll\0".encode_utf16().collect();
        let Some(f) = GetProcAddress(GetModuleHandleW(user.as_ptr()), c"SetWindowCompositionAttribute".as_ptr() as *const u8) else { return false };
        let set: Set = std::mem::transmute(f);
        // 4: the blurred, frosted look, with a dark tint (alpha, blue, green, red); 0: off.
        let mut a = Accent { state: if on { 4 } else { 0 }, flags: 0, colour: 0x5A14_1210, animation: 0 };
        let mut d = Attr { attr: 19, data: &mut a, size: std::mem::size_of::<Accent>() };
        let ok = set(h.0 as _, &mut d) != 0;
        GLASS_NOW.store(ok && on, Ordering::SeqCst);
        ok && on
    }
}

fn alt_held() -> bool {
    unsafe { windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState(0x12) as u16 & 0x8000 != 0 }
}

struct Session {
    items: Vec<SwitchItem>,
    sel: usize,
    began: Instant,
    shown: bool,
    /// Started by a swipe: when the last swipe was (no Alt is held to let go of).
    swiped: Option<Instant>,
    /// Driven by fingers on the trackpad: it ends when they lift.
    pad: bool,
    /// The row's width (CSS pixels) and the screen's scale, for placing the peek.
    w_css: f64,
    k: f64,
}

fn drop_peek() {
    let old = THUMB.swap(0, Ordering::SeqCst);
    if old != 0 {
        unsafe { windows_sys::Win32::Graphics::Dwm::DwmUnregisterThumbnail(old) };
    }
}

/// Show the window you're on, live, above the row: as big as fits, never bigger than it is.
fn peek(w: &WebviewWindow, ses: &Session) {
    use windows_sys::Win32::Foundation::{RECT, SIZE};
    use windows_sys::Win32::Graphics::Dwm::{
        DwmQueryThumbnailSourceSize, DwmRegisterThumbnail, DwmUnregisterThumbnail, DwmUpdateThumbnailProperties, DWM_THUMBNAIL_PROPERTIES, DWM_TNP_OPACITY, DWM_TNP_RECTDESTINATION,
        DWM_TNP_VISIBLE,
    };
    drop_peek();
    let Some(it) = ses.items.get(ses.sel) else { return };
    let (Ok(dest), Ok(src)) = (w.hwnd(), it.id.parse::<usize>()) else { return };
    unsafe {
        let mut t: isize = 0;
        if DwmRegisterThumbnail(dest.0 as _, src as _, &mut t) != 0 || t == 0 {
            return;
        }
        let mut size = SIZE { cx: 0, cy: 0 };
        if DwmQueryThumbnailSourceSize(t, &mut size) != 0 || size.cx <= 0 || size.cy <= 0 {
            DwmUnregisterThumbnail(t);
            return;
        }
        let k = ses.k;
        let (aw, ah) = ((ses.w_css - 2.0 * PAD) * k, PEEK * k);
        let f = (aw / size.cx as f64).min(ah / size.cy as f64).min(1.0);
        let (tw, th) = (size.cx as f64 * f, size.cy as f64 * f);
        let (x, y) = (PAD * k + (aw - tw) / 2.0, TOP * k + (ah - th) / 2.0);
        let mut p: DWM_THUMBNAIL_PROPERTIES = std::mem::zeroed();
        p.dwFlags = DWM_TNP_RECTDESTINATION | DWM_TNP_VISIBLE | DWM_TNP_OPACITY;
        p.rcDestination = RECT { left: x.round() as i32, top: y.round() as i32, right: (x + tw).round() as i32, bottom: (y + th).round() as i32 };
        p.opacity = 255;
        p.fVisible = 1;
        if DwmUpdateThumbnailProperties(t, &p) != 0 {
            DwmUnregisterThumbnail(t);
            return;
        }
        THUMB.store(t, Ordering::SeqCst);
    }
}

fn worker(app: AppHandle, rx: std::sync::mpsc::Receiver<Msg>) {
    let mut s: Option<Session> = None;
    let mut alt_gone = 0u8;
    loop {
        // Idle: wait for a key. A row up: also look whether Alt is still held (a release the
        // hook never saw must not leave the row hanging), and show the row once the hold is
        // long enough to be a look and not a quick flip.
        let msg = if s.is_some() { rx.recv_timeout(Duration::from_millis(40)).ok() } else { rx.recv().ok() };
        // A swipe is a step that carries its own letting-go.
        let (msg, swipe, pad) = match msg {
            Some(Msg::Swipe(d)) => {
                ACTIVE.store(true, Ordering::SeqCst);
                (Some(Msg::Step(d)), true, false)
            }
            Some(Msg::Pad(Some(d))) => {
                ACTIVE.store(true, Ordering::SeqCst);
                (Some(Msg::Step(d)), false, true)
            }
            Some(Msg::Pad(None)) => (Some(Msg::Commit), false, false),
            m => (m, false, false),
        };
        match msg {
            Some(Msg::Step(d)) => match s.as_mut() {
                None => {
                    let items = crate::win::switch_windows();
                    if items.is_empty() {
                        ACTIVE.store(false, Ordering::SeqCst);
                        continue;
                    }
                    let n = items.len() as i32;
                    // The first Tab goes to the window you were in before this one.
                    let from = items.iter().position(|i| i.front).map(|i| i as i32).unwrap_or(-1);
                    let sel = if from < 0 { if d > 0 { 0 } else { n - 1 } } else { (from + d).rem_euclid(n) };
                    alt_gone = 0;
                    let mut ses = Session { items, sel: sel as usize, began: Instant::now(), shown: false, swiped: swipe.then(Instant::now), pad, w_css: 0.0, k: 1.0 };
                    // Up at once: a wait before it shows reads as lag.
                    show(&app, &mut ses);
                    s = Some(ses);
                }
                Some(ses) => {
                    let n = ses.items.len() as i32;
                    ses.sel = (ses.sel as i32 + d).rem_euclid(n) as usize;
                    if swipe {
                        ses.swiped = Some(Instant::now());
                    }
                    if ses.shown {
                        let _ = app.emit_to("alttab", "ck://alttab-sel", ses.sel);
                        if PEEK_ON.load(Ordering::SeqCst) {
                            if let Some(w) = app.get_webview_window("alttab") {
                                peek(&w, ses);
                            }
                        }
                    } else {
                        // A second Tab: you're choosing, so show it now.
                        show(&app, ses);
                    }
                }
            },
            Some(Msg::Swipe(_)) | Some(Msg::Pad(_)) => {}
            Some(Msg::Pick(i)) => {
                if let Some(mut ses) = s.take() {
                    if i < ses.items.len() {
                        ses.sel = i;
                    }
                    finish(&app, ses, true);
                }
            }
            Some(Msg::Commit) => {
                if let Some(ses) = s.take() {
                    finish(&app, ses, true);
                }
                ACTIVE.store(false, Ordering::SeqCst);
            }
            Some(Msg::Cancel) => {
                if let Some(ses) = s.take() {
                    finish(&app, ses, false);
                }
                ACTIVE.store(false, Ordering::SeqCst);
            }
            None => {
                let Some(ses) = s.as_mut() else { continue };
                if ses.pad {
                    // The fingers say when it's over (and the trackpad stops talking if they
                    // left without a word: then it's over too).
                    if ses.began.elapsed() > Duration::from_secs(20) {
                        if let Some(ses) = s.take() {
                            finish(&app, ses, false);
                        }
                    }
                    if let Some(ses) = s.as_mut() {
                        if !ses.shown && ses.began.elapsed() > Duration::from_millis(40) {
                            show(&app, ses);
                        }
                    }
                    continue;
                }
                if let Some(at) = ses.swiped {
                    // Swiped there: go, once the fingers have been still for a moment.
                    if at.elapsed() > Duration::from_millis(650) {
                        if let Some(ses) = s.take() {
                            finish(&app, ses, true);
                        }
                    }
                    continue;
                }
                if alt_held() {
                    alt_gone = 0;
                } else {
                    alt_gone += 1;
                }
                if alt_gone >= 3 {
                    if let Some(ses) = s.take() {
                        finish(&app, ses, true);
                    }
                    continue;
                }
                if !ses.shown && ses.began.elapsed() > Duration::from_millis(40) {
                    show(&app, ses);
                }
            }
        }
    }
}

fn show(app: &AppHandle, ses: &mut Session) {
    ses.shown = true;
    let Some(w) = build(app) else { return };
    let mut icons = HashMap::new();
    let mut missing = Vec::new();
    let cells: Vec<Cell> = ses
        .items
        .iter()
        .map(|it| {
            let (key, icon) = crate::switcher::icon_known(it);
            match icon {
                Some(url) => {
                    icons.insert(key.clone(), url);
                }
                None => missing.push(it.clone()),
            }
            Cell { id: it.id.clone(), app: it.app.clone(), title: it.title.clone(), icon: key, min: it.min }
        })
        .collect();
    // On the screen the pointer is on, in the middle; one row, the icons smaller if there
    // are more windows than fit.
    let (cx, cy, sw, k) = {
        use windows_sys::Win32::Foundation::POINT;
        let mut p = POINT { x: 0, y: 0 };
        unsafe { windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos(&mut p) };
        match crate::win::screen_at(p.x as f64, p.y as f64) {
            Some(scr) => (scr.full.x + scr.full.w / 2.0, scr.full.y + scr.full.h / 2.0, scr.full.w, scr.scale),
            None => (960.0, 540.0, 1920.0, 1.0),
        }
    };
    let n = cells.len().max(1) as f64;
    let max_w = sw / k * 0.92;
    let cell = CELL.min(((max_w - 2.0 * PAD) / n).floor()).max(30.0);
    let w_css = (n * cell + 2.0 * PAD).max(340.0).min(max_w);
    let peek_on = PEEK_ON.load(Ordering::SeqCst);
    let h_css = if peek_on { TOP + PEEK + H } else { H };
    ses.w_css = w_css;
    ses.k = k;
    let (pw, ph) = ((w_css * k).round(), (h_css * k).round());
    let _ = w.set_size(tauri::PhysicalSize::new(pw as u32, ph as u32));
    let _ = w.set_position(tauri::PhysicalPosition::new((cx - pw / 2.0).round() as i32, (cy - ph / 2.0).round() as i32));
    crate::shape::rounded(&w, 0.0, 0.0, w_css, h_css, 22.0);
    let glass_on = glass(&w, GLASS.load(Ordering::SeqCst));
    let _ = w.emit("ck://alttab", Row { items: cells, sel: ses.sel, icons, peek: peek_on, glass: glass_on });
    crate::coach::show_quietly(&w);
    if peek_on {
        peek(&w, ses);
    }
    if let Ok(h) = w.hwnd() {
        use windows_sys::Win32::UI::WindowsAndMessaging::{SetWindowPos, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE};
        unsafe { SetWindowPos(h.0 as _, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE) };
    }
    // Icons the switcher hasn't met yet come a moment later.
    if !missing.is_empty() {
        let app = app.clone();
        std::thread::spawn(move || {
            let mut got = HashMap::new();
            for it in &missing {
                if let (key, Some(url)) = crate::switcher::icon_now(it) {
                    got.insert(key, url);
                }
            }
            if !got.is_empty() {
                let _ = app.emit_to("alttab", "ck://alttab-icons", got);
            }
        });
    }
}

fn finish(app: &AppHandle, ses: Session, go: bool) {
    ACTIVE.store(false, Ordering::SeqCst);
    drop_peek();
    if ses.shown {
        if let Some(w) = app.get_webview_window("alttab") {
            crate::coach::hide_quietly(&w);
            let _ = w.emit("ck://alttab-close", ());
        }
    }
    if !go {
        return;
    }
    if let Some(it) = ses.items.get(ses.sel) {
        let mut ok = true;
        if !it.front || it.min {
            ok = crate::win::switch_to(&it.id, false);
            if !ok {
                // Windows can say no to the first ask while a key is on its way: once more,
                // the way Windows' own switcher brings a window forward.
                std::thread::sleep(Duration::from_millis(40));
                if let Ok(h) = it.id.parse::<usize>() {
                    unsafe { windows_sys::Win32::UI::WindowsAndMessaging::SwitchToThisWindow(h as _, 1) };
                    std::thread::sleep(Duration::from_millis(60));
                    ok = unsafe { windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow() } as usize == h;
                }
                if !ok {
                    ok = crate::win::switch_to(&it.id, false);
                }
            }
            if !ok {
                crate::log(&format!("alt+tab: Windows didn't bring {} to the front", it.app));
            }
        }
        if let Ok(mut l) = LAST.lock() {
            *l = format!("picked {} of {} ({}), in front after: {ok}; the row: {}", ses.sel + 1, ses.items.len(), it.app, ses.items.iter().map(|i| format!("{}{}", i.app, if i.front { "*" } else { "" })).collect::<Vec<_>>().join(", "));
        }
    }
    static SAID: AtomicBool = AtomicBool::new(false);
    if !SAID.swap(true, Ordering::SeqCst) {
        crate::log(&format!("alt+tab: Cat Key's own row switched windows ({} open)", ses.items.len()));
    }
}

/// From the trackpad: a step along the row (it comes up with the first), or the fingers lifted.
pub fn pad(step: Option<i32>) {
    if step.is_some() && !ON.load(Ordering::Relaxed) {
        return;
    }
    send(Msg::Pad(step));
}

/// A click on an icon in the row.
pub fn pick(index: usize) {
    send(Msg::Pick(index));
}

// ------------------------------------------------------------------ the build's own check

/// What the last row did (for the build's own check).
static LAST: Mutex<String> = Mutex::new(String::new());
pub fn ci_last() -> String {
    LAST.lock().map(|l| l.clone()).unwrap_or_default()
}

/// Is the row's window showing, is a row up, and is Windows drawing a peek into it?
pub fn ci_state() -> (bool, bool, bool) {
    let shown = APP.lock().ok().and_then(|a| a.clone()).and_then(|a| a.get_webview_window("alttab")).and_then(|w| w.is_visible().ok()).unwrap_or(false);
    let _ = GLASS_NOW.load(Ordering::SeqCst);
    (shown, ACTIVE.load(Ordering::SeqCst), THUMB.load(Ordering::SeqCst) != 0)
}
