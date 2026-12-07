//! Cat Key's own Alt+Tab (Windows): one compact row of your open windows' icons, in the
//! middle of the screen, like a Mac's. Hold Alt and press Tab to walk along it (Shift+Tab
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

static APP: Mutex<Option<AppHandle>> = Mutex::new(None);
static ON: AtomicBool = AtomicBool::new(false);
/// A row is up (or about to be): Tab, the arrows, Esc and Alt's release are its keys.
static ACTIVE: AtomicBool = AtomicBool::new(false);
/// Keys whose press the row took: their release is the row's too (Tab, Esc, ←, →).
static TOOK: AtomicU32 = AtomicU32::new(0);
static TX: Mutex<Option<Sender<Msg>>> = Mutex::new(None);

enum Msg {
    Step(i32),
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
pub fn start(app: &AppHandle, on: bool) {
    *APP.lock().unwrap() = Some(app.clone());
    let (tx, rx) = channel::<Msg>();
    *TX.lock().unwrap() = Some(tx);
    ON.store(on, Ordering::SeqCst);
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

/// The setting changed.
pub fn set_on(on: bool) {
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
        .inner_size(400.0, H)
        .decorations(false)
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

fn alt_held() -> bool {
    unsafe { windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState(0x12) as u16 & 0x8000 != 0 }
}

struct Session {
    items: Vec<SwitchItem>,
    sel: usize,
    began: Instant,
    shown: bool,
}

fn worker(app: AppHandle, rx: std::sync::mpsc::Receiver<Msg>) {
    let mut s: Option<Session> = None;
    let mut alt_gone = 0u8;
    loop {
        // Idle: wait for a key. A row up: also look whether Alt is still held (a release the
        // hook never saw must not leave the row hanging), and show the row once the hold is
        // long enough to be a look and not a quick flip.
        let msg = if s.is_some() { rx.recv_timeout(Duration::from_millis(40)).ok() } else { rx.recv().ok() };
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
                    s = Some(Session { items, sel: sel as usize, began: Instant::now(), shown: false });
                }
                Some(ses) => {
                    let n = ses.items.len() as i32;
                    ses.sel = (ses.sel as i32 + d).rem_euclid(n) as usize;
                    if ses.shown {
                        let _ = app.emit_to("alttab", "ck://alttab-sel", ses.sel);
                    } else {
                        // A second Tab: you're choosing, so show it now.
                        show(&app, ses);
                    }
                }
            },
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
                if !ses.shown && ses.began.elapsed() > Duration::from_millis(130) {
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
    let w_css = (n * cell + 2.0 * PAD).max(220.0).min(max_w);
    let (pw, ph) = ((w_css * k).round(), (H * k).round());
    let _ = w.set_size(tauri::PhysicalSize::new(pw as u32, ph as u32));
    let _ = w.set_position(tauri::PhysicalPosition::new((cx - pw / 2.0).round() as i32, (cy - ph / 2.0).round() as i32));
    crate::shape::rounded(&w, 0.0, 0.0, w_css, H, 22.0);
    let _ = w.emit("ck://alttab", Row { items: cells, sel: ses.sel, icons });
    crate::coach::show_quietly(&w);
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
    if ses.shown {
        if let Some(w) = app.get_webview_window("alttab") {
            let _ = w.hide();
            let _ = w.emit("ck://alttab-close", ());
        }
    }
    if !go {
        return;
    }
    if let Some(it) = ses.items.get(ses.sel) {
        if !it.front || it.min {
            let ok = crate::win::switch_to(&it.id, false);
            if !ok {
                crate::log(&format!("alt+tab: Windows didn't bring {} to the front", it.app));
            }
        }
    }
    static SAID: AtomicBool = AtomicBool::new(false);
    if !SAID.swap(true, Ordering::SeqCst) {
        crate::log(&format!("alt+tab: Cat Key's own row switched windows ({} open)", ses.items.len()));
    }
}

/// A click on an icon in the row.
pub fn pick(index: usize) {
    send(Msg::Pick(index));
}

// ------------------------------------------------------------------ the build's own check

/// Is the row's window showing, and is a row up?
pub fn ci_state() -> (bool, bool) {
    let shown = APP.lock().ok().and_then(|a| a.clone()).and_then(|a| a.get_webview_window("alttab")).and_then(|w| w.is_visible().ok()).unwrap_or(false);
    (shown, ACTIVE.load(Ordering::SeqCst))
}
