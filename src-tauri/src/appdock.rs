//! The Cat Taskbar (the Cat Dock): a black bar of apps along the bottom (or a side) of the
//! screen, with a cat's ears on its ends and a tail hanging off it. By default it takes the
//! Windows taskbar's place (see taskbar.rs): Start on the left, your apps, then the network,
//! sound, battery and the clock on the right. Your pinned apps and the ones that
//! are open, a paw print under each open one, a wave of magnification as the pointer slides
//! along it, and the song playing and a running focus timer as little tiles. Click an app
//! to open it or bring it to the front.
//!
//! One see-through window along the edge, clipped to the bar itself, so clicks anywhere
//! else reach the apps underneath. It never takes the keyboard, it stays out of Alt+Tab,
//! and it tucks itself away while a window is maximized or a game fills the screen (point
//! at the edge and it comes back).
//!
//! On a Mac it's the Cat Dock: Apple's Dock hides itself while it's on (its own setting,
//! put back when the Cat Dock goes or Cat Key quits), Apple's Dock's apps come along the first
//! time, and the cat's nose opens Cat Start, a cat's folder opens Finder and the litter box
//! is the Bin. A Mac keeps no room for anyone's bar, so it slides away whenever the app you're
//! in has a window over it, and comes back when you point at the bottom of the screen.

use crate::shape::SeeThrough;
use catkey_core::config::{AppDockSettings, DockPin};
use serde::Serialize;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

/// How deep the window is (CSS pixels), how far it reaches from its edge: the bar, the icons rising over it, and room
/// above for its menus (the window is clipped to what shows, so the rest takes no clicks).
const DEPTH: f64 = 420.0;
/// In the taskbar's place, how much of the edge Windows keeps free for it (CSS pixels): the
/// bar (46) and the air under it (5). Maximized windows stop at the top of the bar, and its
/// ears sit over them.
const ROOM: f64 = 51.0;

/// The room kept for the bar at its chosen size: its 30px icons grow or shrink with it, the
/// rest of its depth stays.
fn room_for(s: &AppDockSettings) -> f64 {
    ROOM + 30.0 * (s.size.clamp(70, 160) as f64 / 100.0 - 1.0)
}

static APP: Mutex<Option<AppHandle>> = Mutex::new(None);
static NOW: Mutex<Option<AppDockSettings>> = Mutex::new(None);
static WATCHING: AtomicBool = AtomicBool::new(false);
/// What the page last got, so it's only told about changes.
static LAST: Mutex<Option<(Vec<DockApp>, bool)>> = Mutex::new(None);
static ICONS: Mutex<Option<HashMap<String, String>>> = Mutex::new(None);
/// One of the bar's menus is open: it closes when you click somewhere else.
static MENU_OPEN: AtomicBool = AtomicBool::new(false);

/// One app on the dock: pinned, open, or both.
#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DockApp {
    /// The program's path (lower case), or a Store app's window title.
    pub key: String,
    pub name: String,
    pub path: String,
    pub pinned: bool,
    /// Its windows, newest first (empty: not open).
    pub windows: Vec<String>,
    pub front: bool,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct DockInfo {
    pub settings: AppDockSettings,
    pub apps: Vec<DockApp>,
    pub tucked: bool,
}

fn app_handle() -> Option<AppHandle> {
    APP.lock().ok()?.clone()
}

pub fn settings() -> AppDockSettings {
    NOW.lock().ok().and_then(|n| n.clone()).unwrap_or_default()
}

pub fn start(app: &AppHandle, s: &AppDockSettings) {
    *APP.lock().unwrap() = Some(app.clone());
    #[cfg(target_os = "macos")]
    quit_on_term(app);
    set_settings(s);
}

/// A Mac: asked to stop from outside (`kill`, an installer), Cat Key still quits properly,
/// so Apple's Dock comes back as it was.
#[cfg(target_os = "macos")]
fn quit_on_term(app: &AppHandle) {
    static TERM: AtomicBool = AtomicBool::new(false);
    extern "C" fn on_term(_: libc::c_int) {
        TERM.store(true, Ordering::SeqCst);
    }
    unsafe {
        libc::signal(libc::SIGTERM, on_term as extern "C" fn(libc::c_int) as libc::sighandler_t);
    }
    let app = app.clone();
    spawn!(move || loop {
        std::thread::sleep(Duration::from_millis(200));
        if TERM.load(Ordering::SeqCst) {
            crate::log("asked to stop: quitting properly");
            stop();
            app.exit(0);
            break;
        }
    });
}

pub fn set_settings(s: &AppDockSettings) {
    let before = NOW.lock().unwrap().replace(s.clone());
    let Some(app) = app_handle() else { return };
    if !cfg!(any(windows, target_os = "macos")) {
        return;
    }
    let _ = app.emit_to("appdock", "ck://appdock-settings", s);
    let moved = before.as_ref().map(|b| b.edge != s.edge || b.size != s.size).unwrap_or(true);
    #[cfg(target_os = "macos")]
    if before.as_ref().map(|b| (b.hide.as_str(), b.autohide) != (s.hide.as_str(), s.autohide)).unwrap_or(true) {
        TUCK_HELD.store(false, Ordering::SeqCst);
    }
    let replaced = before.as_ref().map(|b| (b.replace, b.autohide, b.hide == "covered") != (s.replace, s.autohide, s.hide == "covered")).unwrap_or(true);
    // The Windows key alone opens Cat Start while the Cat Taskbar has the taskbar's place.
    #[cfg(windows)]
    crate::hook::WIN_START.store(s.on && s.replace && s.win_key, std::sync::atomic::Ordering::SeqCst);
    #[cfg(windows)]
    crate::hook::WIN_NUMBERS.store(s.on && s.replace && s.win_numbers, std::sync::atomic::Ordering::SeqCst);
    if !s.on || !s.replace || !s.tray {
        crate::systray::stop();
    }
    // The first time it takes the taskbar's place, the apps pinned there come along.
    if s.on && s.replace && !s.windows_pins {
        let app3 = app.clone();
        spawn!(move || bring_windows_pins(&app3));
    }
    // Pins to an app version that has been updated away (or inside a Mac app's bundle).
    if s.on && s.pinned.iter().any(|p| fresh_pin_path(&p.path) != p.path) {
        static FRESHENED: AtomicBool = AtomicBool::new(false);
        if !FRESHENED.swap(true, Ordering::SeqCst) {
            let app5 = app.clone();
            spawn!(move || {
                freshen_pins(&app5);
                FRESHENED.store(false, Ordering::SeqCst);
            });
        }
    }
    // Pins brought over before 2.11 that point at Update.exe (which opens nothing on its
    // own): switch them to the app itself, once.
    #[cfg(windows)]
    if s.on && s.pinned.iter().any(|p| crate::win::file_name_lower(&p.path) == "update.exe") {
        static FIXED: AtomicBool = AtomicBool::new(false);
        if !FIXED.swap(true, Ordering::SeqCst) {
            let app4 = app.clone();
            spawn!(move || fix_update_pins(&app4));
        }
    }
    if s.on {
        let app2 = app.clone();
        spawn!(move || {
            let w = match app2.get_webview_window("appdock") {
                Some(w) => w,
                None => match build(&app2) {
                    Some(w) => w,
                    None => return,
                },
            };
            // The newest settings (more may have come while the window was being made).
            let s2 = settings();
            // The taskbar's place first, so the bar lands at the very edge of the screen.
            let k = w.scale_factor().unwrap_or(1.0);
            // Hidden always, or over full windows: windows get the whole screen (no room kept).
            let room = (!s2.autohide && s2.hide != "covered").then(|| (s2.edge.clone(), (room_for(&s2) * k).round() as i32));
            #[cfg(windows)]
            let bar = w.hwnd().map(|h| h.0 as isize).unwrap_or(0);
            #[cfg(not(windows))]
            let bar = 0;
            crate::taskbar::apply(s2.replace, room, bar);
            let hidden = !w.is_visible().unwrap_or(false);
            if moved || replaced || hidden {
                place(&w);
            }
            if hidden {
                reveal(&w);
            }
            push(true);
        });
        watch();
    } else {
        crate::taskbar::apply(false, None, 0);
        if let Some(w) = app.get_webview_window("appdock") {
            crate::shape::hide(&w);
        }
    }
}

/// Cat Key is quitting: the Windows taskbar back, as it was.
pub fn stop() {
    if crate::taskbar::replacing() {
        crate::taskbar::restore();
    }
}

fn reveal(w: &WebviewWindow) {
    #[cfg(windows)]
    crate::coach::show_quietly(w);
    #[cfg(target_os = "macos")]
    {
        crate::mac_win::show_quietly(w);
        let w2 = w.clone();
        spawn!(move || {
            std::thread::sleep(Duration::from_millis(250));
            crate::shape::moved(&w2);
        });
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    let _ = w.show();
}

fn build(app: &AppHandle) -> Option<WebviewWindow> {
    // One at a time: settings that arrive while it's being made use the window this makes.
    static BUILDING: AtomicBool = AtomicBool::new(false);
    if BUILDING.swap(true, Ordering::SeqCst) {
        return None;
    }
    let made = build_now(app);
    BUILDING.store(false, Ordering::SeqCst);
    made
}

fn build_now(app: &AppHandle) -> Option<WebviewWindow> {
    let b = WebviewWindowBuilder::new(app, "appdock", WebviewUrl::App("appdock.html".into()))
        .title("Cat Dock")
        .inner_size(900.0, DEPTH)
        .decorations(false)
        .see_through()
        .shadow(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .focused(false)
        .visible(false);
    // Files dropped on it come in as the window's own drops, on Windows as on a Mac (the dock
    // never uses the page's own drag and drop, which this turns off on Windows).
    // A click on the dock works straight away, even while you're in another app.
    #[cfg(target_os = "macos")]
    let b = b.accept_first_mouse(true);
    let w = b.build().map_err(|e| crate::log(&format!("cat dock window: {e}"))).ok()?;
    // At the Dock's own height, on every Space and over full-screen apps (tucked away there).
    // Files dragged over it: the page shows where they'd go (an app to open them with, or the
    // litter box, which is the Bin), and says so when they're dropped.
    #[cfg(target_os = "macos")]
    {
        crate::mac_win::set_layer(&w, crate::mac_win::level::DOCK, crate::mac_win::behavior::EVERYWHERE);
        // Clicks go through until the pointer is over the bar (see shape.rs).
        let _ = w.set_ignore_cursor_events(true);
    }
    {
        let w2 = w.clone();
        w.on_window_event(move |e| {
            if let tauri::WindowEvent::DragDrop(ev) = e {
                let k = w2.scale_factor().unwrap_or(1.0);
                let at = |p: &tauri::PhysicalPosition<f64>| [p.x / k, p.y / k];
                let msg = match ev {
                    tauri::DragDropEvent::Enter { position, .. } | tauri::DragDropEvent::Over { position } => serde_json::json!({ "phase": "over", "at": at(position) }),
                    tauri::DragDropEvent::Drop { paths, position } => serde_json::json!({ "phase": "drop", "at": at(position), "paths": paths.iter().map(|p| p.to_string_lossy().to_string()).collect::<Vec<_>>() }),
                    _ => serde_json::json!({ "phase": "leave" }),
                };
                let _ = w2.emit_to("appdock", "ck://appdock-drag", msg);
            }
        });
    }
    #[cfg(windows)]
    {
        crate::dock_drop::tool_window(&w);
        if let Ok(h) = w.hwnd() {
            use windows_sys::Win32::UI::WindowsAndMessaging::{GetWindowLongPtrW, SetWindowLongPtrW, GWL_EXSTYLE, WS_EX_NOACTIVATE};
            unsafe {
                let hwnd = h.0 as windows_sys::Win32::Foundation::HWND;
                let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
                SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex | WS_EX_NOACTIVATE as isize);
            }
        }
    }
    std::thread::sleep(Duration::from_millis(300));
    crate::log("cat dock: window ready");
    Some(w)
}

/// The main screen's work area (above the taskbar), in physical pixels: (x, y, w, h).
fn work_area(w: &WebviewWindow) -> Option<(f64, f64, f64, f64, f64)> {
    let m = w.primary_monitor().ok().flatten().or_else(|| w.current_monitor().ok().flatten())?;
    let k = m.scale_factor();
    #[cfg_attr(not(any(windows, target_os = "macos")), allow(unused_mut))]
    let (mut x, mut y, mut ww, mut hh) = (m.position().x as f64, m.position().y as f64, m.size().width as f64, m.size().height as f64);
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::Foundation::{POINT, RECT};
        use windows_sys::Win32::Graphics::Gdi::{GetMonitorInfoW, MonitorFromPoint, MONITORINFO, MONITOR_DEFAULTTOPRIMARY};
        let mon = MonitorFromPoint(POINT { x: (x + 1.0) as i32, y: (y + 1.0) as i32 }, MONITOR_DEFAULTTOPRIMARY);
        let mut mi: MONITORINFO = std::mem::zeroed();
        mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(mon, &mut mi) != 0 {
            let r: RECT = mi.rcWork;
            x = r.left as f64;
            y = r.top as f64;
            ww = (r.right - r.left) as f64;
            hh = (r.bottom - r.top) as f64;
        }
    }
    // A Mac: over the whole screen while Apple's Dock hides (the menu bar is never in the way
    // at the bottom), or just above Apple's Dock while it stays.
    #[cfg(target_os = "macos")]
    if !settings().replace {
        if let Some((vx, vy, vw, vh)) = crate::mac_win::visible_area() {
            (x, y, ww, hh) = (vx * k, vy * k, vw * k, vh * k);
        }
    }
    Some((x, y, ww, hh, k))
}

/// Along the chosen edge of the main screen's work area, the full length of it.
pub fn place(w: &WebviewWindow) {
    let Some((mut x, mut y, mut ww, mut hh, k)) = work_area(w) else { return };
    // In the taskbar's place it sits right on the edge of the screen, in the room kept for it.
    if settings().replace {
        if let Some((l, t, r, b)) = crate::taskbar::monitor_rect() {
            (x, y, ww, hh) = (l as f64, t as f64, (r - l) as f64, (b - t) as f64);
        }
    }
    let d = DEPTH * k;
    let (px, py, pw, ph) = match settings().edge.as_str() {
        "left" => (x, y, d, hh),
        "right" => (x + ww - d, y, d, hh),
        _ => (x, y + hh - d, ww, d),
    };
    let _ = w.set_size(PhysicalSize::new(pw.round() as u32, ph.round() as u32));
    let _ = w.set_position(PhysicalPosition::new(px.round() as i32, py.round() as i32));
    // Apps asking where "the taskbar" is (Cat Key's tray window answers them) get the bar.
    let st = settings();
    let r = room_for(&st) * k;
    let (l, t, rr, b) = match st.edge.as_str() {
        "left" => (x, y, x + r, y + hh),
        "right" => (x + ww - r, y, x + ww, y + hh),
        _ => (x, y + hh - r, x + ww, y + hh),
    };
    crate::systray::set_rect(l.round() as i32, t.round() as i32, rr.round() as i32, b.round() as i32);
    #[cfg(target_os = "macos")]
    crate::shape::moved(w);
}

/// The dock's apps: pinned first (in your order), then the other open ones (oldest first, so
/// they don't jump around).
#[cfg_attr(target_os = "macos", allow(unreachable_code, unused_variables))]
fn apps(s: &AppDockSettings) -> Vec<DockApp> {
    #[cfg(target_os = "macos")]
    return mac_apps(s);
    #[cfg(windows)]
    let wins = crate::switcher::with_own(crate::win::switch_windows());
    #[cfg(not(windows))]
    let wins: Vec<crate::switcher::SwitchItem> = Vec::new();
    let key_of = |path: &str, title: &str| if path.is_empty() { title.to_string() } else { path.to_lowercase() };
    let mut out: Vec<DockApp> = s
        .pinned
        .iter()
        .map(|p| DockApp { key: p.path.to_lowercase(), name: p.name.clone(), path: p.path.clone(), pinned: true, windows: Vec::new(), front: false })
        .collect();
    let mut opened: Vec<DockApp> = Vec::new();
    for w in &wins {
        let key = key_of(&w.path, &w.app);
        // A pinned app that's open shows once: the same program, the same Windows app id
        // (Store apps, Claude, Discord…), or the shortcut's program.
        #[cfg(windows)]
        let aumid = window_aumid_cached(&w.id);
        #[cfg(windows)]
        let same = |a: &DockApp| a.key == key || (a.pinned && crate::win::pin_matches(&a.path, &a.name, &w.path, &w.app, &aumid));
        #[cfg(not(windows))]
        let same = |a: &DockApp| a.key == key;
        if let Some(a) = out.iter_mut().find(|a| same(a)) {
            a.windows.push(w.id.clone());
            a.front |= w.front;
        } else if s.running {
            if let Some(a) = opened.iter_mut().find(|a| a.key == key) {
                a.windows.push(w.id.clone());
                a.front |= w.front;
            } else {
                opened.push(DockApp { key, name: w.app.clone(), path: w.path.clone(), pinned: false, windows: vec![w.id.clone()], front: w.front });
            }
        }
    }
    // Switch order is newest first; the dock keeps open apps in a steady order by name.
    opened.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    out.extend(opened);
    out
}

/// A Mac: one icon per app (its windows are one app's), the app you're in lit up. An open
/// app's only "window" is its process id. Pinned first, in your order, then the other open ones.
#[cfg(target_os = "macos")]
fn mac_apps(s: &AppDockSettings) -> Vec<DockApp> {
    let front = crate::mac_switch::front_pid();
    let mut out: Vec<DockApp> = s
        .pinned
        .iter()
        .map(|p| DockApp { key: p.path.to_lowercase(), name: p.name.clone(), path: p.path.clone(), pinned: true, windows: Vec::new(), front: false })
        .collect();
    let mut opened: Vec<DockApp> = Vec::new();
    for a in crate::mac_switch::running() {
        let key = if a.path.is_empty() { a.name.clone() } else { a.path.to_lowercase() };
        let is_front = Some(a.pid) == front;
        if let Some(d) = out.iter_mut().find(|d| d.key == key) {
            d.windows.push(a.pid.to_string());
            d.front |= is_front;
        } else if s.running {
            opened.push(DockApp { key, name: a.name, path: a.path, pinned: false, windows: vec![a.pid.to_string()], front: is_front });
        }
    }
    opened.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    out.extend(opened);
    out
}

/// The switcher's list with the Cat Taskbar's pins in it: each open window says whether its
/// app is pinned, and pinned apps that aren't open come last (closed).
pub fn with_pins(mut items: Vec<crate::switcher::SwitchItem>) -> Vec<crate::switcher::SwitchItem> {
    let s = settings();
    if !s.on {
        return items;
    }
    let mut open_pins = vec![false; s.pinned.len()];
    for it in items.iter_mut() {
        for (i, p) in s.pinned.iter().enumerate() {
            #[cfg(windows)]
            let same = p.path.eq_ignore_ascii_case(&it.path) || crate::win::pin_matches(&p.path, &p.name, &it.path, &it.app, &window_aumid_cached(&it.id));
            #[cfg(not(windows))]
            let same = p.path.eq_ignore_ascii_case(&it.path);
            if same {
                it.pinned = true;
                open_pins[i] = true;
            }
        }
    }
    for (i, p) in s.pinned.iter().enumerate() {
        if !open_pins[i] {
            items.push(crate::switcher::SwitchItem {
                id: format!("pin:{}", p.path),
                title: String::new(),
                app: p.name.clone(),
                exe: String::new(),
                path: p.path.clone(),
                front: false,
                min: false,
                can_close: false,
                pinned: true,
                closed: true,
            });
        }
    }
    items
}

/// Open a pinned app (a program, a shortcut or a Store app).
pub fn open_pinned(path: &str) -> Result<(), String> {
    #[cfg(any(windows, target_os = "macos"))]
    {
        crate::win::launch(&fresh_pin_path(path), "")
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = path;
        Err("Windows only.".into())
    }
}

/// A window's Windows app id, looked up once a while per window.
#[cfg(windows)]
fn window_aumid_cached(id: &str) -> String {
    use std::collections::HashMap;
    static CACHE: Mutex<Option<(std::time::Instant, HashMap<String, String>)>> = Mutex::new(None);
    let mut g = CACHE.lock().unwrap();
    let fresh = g.as_ref().map(|(at, _)| at.elapsed().as_secs() < 30).unwrap_or(false);
    if !fresh {
        *g = Some((std::time::Instant::now(), HashMap::new()));
    }
    let map = &mut g.as_mut().unwrap().1;
    if let Some(v) = map.get(id) {
        return v.clone();
    }
    let v = id.parse::<usize>().map(crate::win::window_aumid).unwrap_or_default();
    map.insert(id.to_string(), v.clone());
    v
}

/// Pointed at the edge while the bar was away: it shows until the pointer leaves it.
static PEEK: AtomicBool = AtomicBool::new(false);

/// Should the dock tuck itself away right now (a maximized window or a game in front)?
fn should_tuck(s: &AppDockSettings) -> bool {
    if PEEK.load(Ordering::SeqCst) {
        return false;
    }
    tuck_wanted(s)
}

/// The edge the bar is on: is the pointer at it (within a couple of pixels of the screen's
/// edge), and how far from it is it? On the screen the bar is on only.
fn at_edge(s: &AppDockSettings) -> Option<(bool, f64, f64)> {
    let (x, y) = crate::win::pointer()?;
    let scr = crate::win::screen_at(x, y)?;
    // The bar's screen: the one its window is on. A Mac answers that from where the window
    // was last measured: asking the window waits for the main thread (every 50 ms, that
    // slowed the bar's coming and going, and the main thread with it).
    #[cfg(target_os = "macos")]
    let (cx, cy) = match crate::shape::frame_of("appdock") {
        Some((fx, fy, fw, fh)) => (fx + fw / 2.0, fy + fh / 2.0),
        None => {
            let w = app_handle()?.get_webview_window("appdock")?;
            let (pos, size) = (w.outer_position().ok()?, w.outer_size().ok()?);
            let k = w.scale_factor().unwrap_or(1.0);
            ((pos.x as f64 + size.width as f64 / 2.0) / k, (pos.y as f64 + size.height as f64 / 2.0) / k)
        }
    };
    #[cfg(not(target_os = "macos"))]
    let (cx, cy) = {
        let w = app_handle()?.get_webview_window("appdock")?;
        let (pos, size) = (w.outer_position().ok()?, w.outer_size().ok()?);
        (pos.x as f64 + size.width as f64 / 2.0, pos.y as f64 + size.height as f64 / 2.0)
    };
    let f = scr.full;
    if cx < f.x || cx >= f.x + f.w || cy < f.y || cy >= f.y + f.h {
        return None;
    }
    let dist = match s.edge.as_str() {
        "left" => x - f.x,
        "right" => f.x + f.w - 1.0 - x,
        _ => f.y + f.h - 1.0 - y,
    };
    Some((dist <= 2.0 * scr.scale.max(1.0), dist, scr.scale.max(1.0)))
}

/// Brings a tucked-away bar back when you point at its edge, and lets it go again when the
/// pointer has left it. The page sees the pointer only where the bar's window takes it, and a
/// tucked-away bar's window lets it through (on a Mac all of it): so the edge is watched here.
fn watch_edge() {
    std::thread::Builder::new()
        .name("catkey-appdock-edge".into())
        .spawn(|| {
            let mut away_since: Option<Instant> = None;
            let mut next_wait: u64 = 60;
            let mut last_dist: f64 = -1.0;
            loop {
                let peeking = PEEK.load(Ordering::SeqCst);
                // Quick both ways: it comes as soon as the pointer reaches the edge, and goes
                // as soon as the pointer has left it. Far from the edge, or resting, it looks
                // less often (the pointer needs a moment to get there anyway).
                std::thread::sleep(Duration::from_millis(if peeking { 25 } else { next_wait }));
                let s = settings();
                if !s.on {
                    PEEK.store(false, Ordering::SeqCst);
                    next_wait = 200;
                    continue;
                }
                let Some((at, dist, k)) = at_edge(&s) else { next_wait = 120; continue };
                // Resting (not at the edge): it can only get there by moving, so look calmly.
                let resting = (dist - last_dist).abs() < 0.5 && !at;
                last_dist = dist;
                next_wait = if resting { 100 } else if dist <= 120.0 * k { 16 } else if dist <= 360.0 * k { 30 } else { 60 };
                if !peeking {
                    if at && tuck_wanted(&s) {
                        PEEK.store(true, Ordering::SeqCst);
                        away_since = None;
                        push_tuck();
                    }
                    continue;
                }
                // Still over the bar (it reaches about this far from the edge, at its size)?
                // A Mac counts in points already: no scaling there (it was twice as far).
                // On a Mac: over what the bar draws right now (its icons risen with the wave
                // too), with a little room around it.
                #[cfg(target_os = "macos")]
                let over = {
                    let _ = k;
                    match (crate::shape::solid_box("appdock"), crate::mac_switch::pointer()) {
                        (Some((bx, by, bw, bh)), Some((px, py))) if bw > 20.0 && bh > 20.0 => {
                            const ROOM: f64 = 14.0;
                            (px >= bx - ROOM && px <= bx + bw + ROOM && py >= by - ROOM && py <= by + bh + ROOM) || dist <= 3.0
                        }
                        _ => dist <= 40.0 + 60.0 * s.size.clamp(70, 160) as f64 / 100.0,
                    }
                };
                #[cfg(not(target_os = "macos"))]
                let over = dist <= (24.0 + 52.0 * s.size.clamp(70, 160) as f64 / 100.0) * k;
                if over {
                    away_since = None;
                } else if away_since.get_or_insert_with(Instant::now).elapsed() > Duration::from_millis(140) {
                    PEEK.store(false, Ordering::SeqCst);
                    away_since = None;
                    push_tuck();
                }
            }
        })
        .ok();
}

/// Mac, "When covered": a window covered the bar once, so it stays tucked away and only the
/// bottom edge brings it up (until the setting changes).
#[cfg(target_os = "macos")]
static TUCK_HELD: AtomicBool = AtomicBool::new(false);

/// Should the dock tuck itself away right now, leaving aside being pointed at?
fn tuck_wanted(s: &AppDockSettings) -> bool {
    #[cfg(windows)]
    unsafe {
        if s.replace {
            // Never (room kept for it), over full windows ("covered": a maximized window in
            // front, and it slides away), or always.
            return s.autohide || (s.hide == "covered" && crate::island::maximized_in_front()) || crate::coach::full_screen_app();
        }
        match s.hide.as_str() {
            "never" => false,
            "always" => true,
            _ => crate::island::maximized_in_front() || crate::coach::full_screen_app(),
        }
    }
    #[cfg(target_os = "macos")]
    {
        // A Mac keeps no room for the bar: it slides away when the app you're in has a window
        // over it (or fills the screen), and comes back when you point at the edge.
        let mode = if s.autohide { "always" } else { s.hide.as_str() };
        match mode {
            // Kept in place, with windows stopping at it (see keep_room); only macOS's own
            // full screen, a Space of its own, hides it, as it does Apple's Dock.
            "never" => crate::mac_switch::front_in_full_screen(),
            "always" => true,
            _ => {
                let tucked = LAST.lock().ok().and_then(|l| l.as_ref().map(|x| x.1)).unwrap_or(false);
                // Once a window has covered it, it stays away and comes up only while the
                // pointer touches the bottom edge (and goes again after): a window moving off
                // it, another app coming forward, or Cat Key's own island or menus taking the
                // front never bring it up by themselves.
                if tucked || TUCK_HELD.load(Ordering::SeqCst) {
                    return true;
                }
                let mut spot = BAR_SPOT.lock().unwrap_or_else(|e| e.into_inner());
                if !tucked {
                    if let Some(b) = crate::shape::solid_box("appdock").filter(|b| b.2 > 60.0 && b.3 > 30.0) {
                        *spot = Some(b);
                    }
                }
                let covered = match *spot {
                    Some((x, y, w, h)) => crate::mac_switch::front_covers(x, y, w, h),
                    None => crate::mac_switch::front_fills_screen(),
                };
                if covered {
                    TUCK_HELD.store(true, Ordering::SeqCst);
                }
                covered
            }
        }
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = s;
        false
    }
}

/// Where the bar was last seen while it showed (points): what a window has to cover for it
/// to tuck away (Mac).
#[cfg(target_os = "macos")]
static BAR_ROOM: Mutex<f64> = Mutex::new(0.0);

/// Where the Cat Dock is and how much of that edge it takes (points), while it's shown there
/// (not tucked away all the time): panels that open near it (the app switcher) stay clear.
#[cfg(target_os = "macos")]
pub fn room_now() -> Option<(String, f64)> {
    let s = settings();
    let room = *BAR_ROOM.lock().unwrap_or_else(|e| e.into_inner());
    (s.on && !s.autohide && s.hide != "always" && room > 8.0).then(|| (s.edge.clone(), room))
}

/// How much of its edge the bar takes (points, from the page): with "Tuck it away: Never",
/// maximized windows stop there (Mac).
#[tauri::command]
pub fn appdock_room(room: f64) {
    #[cfg(target_os = "macos")]
    {
        *BAR_ROOM.lock().unwrap_or_else(|e| e.into_inner()) = room.clamp(0.0, 200.0);
    }
    #[cfg(not(target_os = "macos"))]
    let _ = room;
}

#[cfg(target_os = "macos")]
static BAR_SPOT: Mutex<Option<(f64, f64, f64, f64)>> = Mutex::new(None);

/// Tell the page what's on the dock, if it changed (or `force`).
/// Only whether it's tucked away, at once (the bar coming or going), without listing the
/// apps again or redrawing them.
fn push_tuck() {
    let s = settings();
    let tuck = should_tuck(&s);
    if let Ok(mut last) = LAST.lock() {
        if let Some(l) = last.as_mut() {
            l.1 = tuck;
        }
    }
    if let Some(app) = app_handle() {
        let _ = app.emit_to("appdock", "ck://appdock-tuck", tuck);
    }
}

fn push(force: bool) {
    let s = settings();
    let list = apps(&s);
    let tuck = should_tuck(&s);
    let changed = {
        let mut last = LAST.lock().unwrap();
        let same = last.as_ref().map(|(l, t)| *l == list && *t == tuck).unwrap_or(false);
        *last = Some((list.clone(), tuck));
        !same
    };
    if changed || force {
        if let Some(app) = app_handle() {
            let _ = app.emit_to("appdock", "ck://appdock", DockInfo { settings: s, apps: list, tucked: tuck });
        }
    }
}

fn watch() {
    if WATCHING.swap(true, Ordering::SeqCst) {
        return;
    }
    watch_edge();
    std::thread::Builder::new()
        .name("catkey-appdock".into())
        .spawn(|| {
            let mut n = 0u32;
            loop {
                std::thread::sleep(Duration::from_millis(240));
                if !settings().on {
                    continue;
                }
                #[cfg(target_os = "macos")]
                {
                    crate::mac_switch::note_front();
                    // Tucked away never: windows maximized or tiled against the bar stop at it.
                    let s = settings();
                    if n % 2 == 0 && !s.autohide && s.hide == "never" {
                        let room = *BAR_ROOM.lock().unwrap_or_else(|e| e.into_inner());
                        crate::mac_switch::keep_room(&s.edge, room);
                        if let Some(app) = app_handle() {
                            crate::mac_switch::keep_room_own(&app, &s.edge, room);
                        }
                    }
                    // A new screen arrangement or resolution: back to the bottom of the main screen.
                    static SCREEN: Mutex<Option<(f64, f64)>> = Mutex::new(None);
                    if n % 20 == 7 {
                        if let Some(nn) = crate::mac_win::notch() {
                            let now = (nn.screen_w, nn.screen_h);
                            let before = SCREEN.lock().unwrap_or_else(|e| e.into_inner()).replace(now);
                            if before.is_some() && before != Some(now) {
                                if let Some(w) = app_handle().and_then(|a| a.get_webview_window("appdock")) {
                                    crate::log("cat dock: the screen changed; back along its edge");
                                    place(&w);
                                }
                            }
                        }
                    }
                }
                crate::taskbar::tick();
                if crate::systray::take_dirty() {
                    if let Some(app) = app_handle() {
                        let _ = app.emit_to("appdock", "ck://tray", TrayInfo { active: crate::systray::active(), icons: crate::systray::list() });
                    }
                }
                n += 1;
                if n % 3 == 0 {
                    push(false);
                }
            }
        })
        .ok();
}

// ------------------------------------------------------------------ commands

#[tauri::command]
pub fn appdock_info() -> DockInfo {
    let s = settings();
    let apps = apps(&s);
    let tucked = should_tuck(&s);
    DockInfo { settings: s, apps, tucked }
}

/// An app's icon (PNG data URL), from its program, or from its window for Store apps.
#[tauri::command]
pub async fn appdock_icon(path: String, window: Option<String>) -> Option<String> {
    let key = if path.is_empty() { format!("w:{}", window.clone().unwrap_or_default()) } else { path.to_lowercase() };
    if let Some(i) = ICONS.lock().ok().and_then(|m| m.as_ref().and_then(|m| m.get(&key).cloned())) {
        return Some(i);
    }
    let got = tauri::async_runtime::spawn_blocking(move || {
        if path.starts_with("catkey:") {
            return crate::switcher::own_icon(&path);
        }
        let path = fresh_pin_path(&path);
        #[cfg(windows)]
        {
            if path.starts_with("shell:") {
                crate::win::thumbnail(&path, 64)
            } else if !path.is_empty() {
                crate::win::icon_data_url(&path)
            } else {
                window.and_then(|w| crate::win::window_icon(&w))
            }
        }
        #[cfg(target_os = "macos")]
        {
            let _ = window;
            // A file in a folder macOS guards (Desktop, Documents, Downloads, iCloud Drive) that
            // isn't an app: the icon for its kind, so the file itself is never touched.
            let home = std::env::var("HOME").unwrap_or_default();
            let guarded = ["Desktop", "Documents", "Downloads", "Library/Mobile Documents"].iter().any(|d| path.starts_with(&format!("{home}/{d}/")));
            if guarded && !path.trim_end_matches('/').ends_with(".app") {
                let ext = std::path::Path::new(&path).extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
                crate::win::icon_for_kind_sized(if ext.is_empty() { "public.data" } else { &ext }, 144.0)
            } else {
                crate::win::icon_data_url_sized(&path, 144.0)
            }
        }
        #[cfg(not(any(windows, target_os = "macos")))]
        {
            let _ = (path, window);
            None::<String>
        }
    })
    .await
    .ok()
    .flatten()?;
    if let Ok(mut m) = ICONS.lock() {
        m.get_or_insert_with(HashMap::new).insert(key, got.clone());
    }
    Some(got)
}

/// A click on an app: open it, bring it to the front, or (already in front) the next of its
/// windows, or tuck it away when it has only one. Returns what happened: "opened",
/// "front", "next", "min" or an error.
#[tauri::command]
pub async fn appdock_click(key: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || click_key(&key)).await.map_err(|e| e.to_string())?
}

/// Windows key + 1 … 9, 0: the app in that place on the Cat Taskbar (0-based), like
/// Windows' own taskbar does it.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn win_number(n: usize) {
    spawn!(move || {
        let list = apps(&settings());
        if let Some(a) = list.get(n) {
            if let Err(e) = click_key(&a.key) {
                crate::log(&format!("cat taskbar: Win+{} didn't open {}: {e}", (n + 1) % 10, a.name));
            }
        }
    });
}

fn click_key(key: &str) -> Result<String, String> {
    {
        let s = settings();
        let list = apps(&s);
        let a = list.into_iter().find(|a| a.key == key).ok_or("That app isn't on the dock any more.")?;
        #[cfg(windows)]
        {
            if a.windows.is_empty() {
                if a.path.is_empty() {
                    return Err("Can't open that one from here.".into());
                }
                crate::win::launch(&a.path, "")?;
                return Ok("opened".into());
            }
            if a.front {
                if a.windows.len() > 1 {
                    // The newest is in front: go to the one that's been waiting longest.
                    let next = a.windows.last().cloned().unwrap_or_default();
                    crate::win::switch_to(&next, false);
                    return Ok("next".into());
                }
                minimize(&a.windows[0]);
                return Ok("min".into());
            }
            crate::win::switch_to(&a.windows[0], false);
            Ok("front".into())
        }
        #[cfg(target_os = "macos")]
        {
            let Some(pid) = a.windows.first().and_then(|p| p.parse::<i32>().ok()) else {
                if a.path.is_empty() {
                    return Err("Can't open that one from here.".into());
                }
                crate::win::launch(&a.path, "")?;
                return Ok("opened".into());
            };
            if a.front {
                // The app you're in: clicked again, it hides (like ⌘H); click once more for it back.
                crate::mac_switch::hide_app(pid);
                return Ok("min".into());
            }
            // No window on screen (all minimised, or none open): ask it the way the Dock does,
            // which brings a window back or opens a new one.
            let reopen = crate::mac_switch::windows_on_screen(pid).is_empty();
            crate::win::switch_to(&pid.to_string(), reopen);
            Ok("front".into())
        }
        #[cfg(not(any(windows, target_os = "macos")))]
        {
            let _ = a;
            Err("The Cat Dock is for Windows.".into())
        }
    }
}

#[cfg(windows)]
fn minimize(id: &str) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_MINIMIZE};
    if let Ok(h) = id.parse::<usize>() {
        unsafe { ShowWindow(h as windows_sys::Win32::Foundation::HWND, SW_MINIMIZE) };
    }
}

/// Right-click → "Open a new window": start the program again.
#[tauri::command]
pub fn appdock_new(path: String) -> Result<(), String> {
    #[cfg(windows)]
    {
        crate::win::launch(&path, "")
    }
    #[cfg(target_os = "macos")]
    {
        // A Mac app opens its new windows itself: bring it forward and ask with ⌘N.
        let open = crate::mac_switch::running().into_iter().find(|a| a.path.eq_ignore_ascii_case(&path));
        match open {
            Some(a) => {
                crate::win::switch_to(&a.pid.to_string(), false);
                spawn!(|| {
                    std::thread::sleep(Duration::from_millis(350));
                    crate::cg::press(&["cmd"], "n");
                });
                Ok(())
            }
            None => crate::win::launch(&path, ""),
        }
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = path;
        Err("The Cat Dock is for Windows.".into())
    }
}

/// Right-click → "Close": ask each of the app's windows to close (they can still ask to save).
#[tauri::command]
pub fn appdock_close(key: String) {
    let s = settings();
    if let Some(a) = apps(&s).into_iter().find(|a| a.key == key) {
        // A Mac: the app quits (it can still ask to save first).
        #[cfg(any(windows, target_os = "macos"))]
        for w in &a.windows {
            crate::win::switch_close(w);
        }
        #[cfg(not(any(windows, target_os = "macos")))]
        let _ = a;
    }
}

/// Keep an app on the dock, or take it off; or move a pinned app to a new place.
#[tauri::command]
pub fn appdock_pin(app: AppHandle, path: String, name: String, pin: bool, at: Option<usize>) {
    if path.is_empty() {
        return;
    }
    let state = app.state::<crate::app::AppState>();
    let mut cfg = state.config.lock().unwrap().clone();
    let pins = &mut cfg.settings.app_dock.pinned;
    let path = fresh_pin_path(&path);
    let key = path.to_lowercase();
    let was = pins.iter().position(|p| p.path.to_lowercase() == key);
    let item = was.map(|i| pins.remove(i)).unwrap_or(DockPin { path, name });
    if pin {
        let i = at.unwrap_or(pins.len()).min(pins.len());
        pins.insert(i, item);
    }
    if let Ok(cfg) = crate::app::apply_config(&app, cfg) {
        let _ = app.emit("ck://settings", &cfg.settings);
    }
}

/// The dock's own settings button: Cat Key on the Cat Dock page.
#[tauri::command]
pub fn appdock_open_settings(app: AppHandle) {
    crate::app::show_main(&app);
    let _ = app.emit_to("main", "ck://goto", "appdock");
}

/// The right end of the Cat Taskbar, and its Start button: "quick" (Wi-Fi, sound and
/// battery: Windows' quick settings), "notes" (the calendar and notifications), "start"
/// (Windows' own Start), "menu" (Start's right-click menu), "search", "desktop",
/// "taskmgr", "settings", "volup", "voldown", "mute", or "tray" (Windows' taskbar for a
/// moment, for its tray icons).
#[tauri::command]
pub fn appdock_system(app: AppHandle, what: String) -> Result<(), String> {
    let _ = &app;
    #[cfg(windows)]
    {
        const WIN: u16 = 0x5B;
        match what.as_str() {
            // Windows' own quick settings (Wi-Fi, Bluetooth, sound, the media playing), as
            // its own taskbar's network and sound icons open them.
            "quick" | "winquick" => crate::taskbar::chord(&[WIN, 0x41]),
            // Cat Key's own control centre, on the island (right-click).
            "catquick" => {
                if crate::island::settings().on {
                    crate::island::open_from_shortcut("ctl");
                } else {
                    crate::taskbar::chord(&[WIN, 0x41]);
                }
            }
            "notes" => crate::taskbar::chord(&[WIN, 0x4E]),
            "start" => crate::taskbar::chord(&[WIN]),
            "menu" => crate::taskbar::chord(&[WIN, 0x58]),
            "search" => crate::taskbar::chord(&[WIN, 0x53]),
            "desktop" => crate::taskbar::chord(&[WIN, 0x44]),
            "taskmgr" => {
                if crate::win::launch("taskmgr.exe", "").is_err() {
                    crate::taskbar::chord(&[0x11, 0x10, 0x1B]);
                }
            }
            "volup" => crate::taskbar::chord(&[0xAF]),
            "voldown" => crate::taskbar::chord(&[0xAE]),
            "mute" => crate::taskbar::chord(&[0xAD]),
            "tray" => crate::taskbar::peek(),
            "settings" => return crate::win::open_url("ms-settings:"),
            // The litter box: the Recycle Bin.
            "trash" => return crate::win::launch("explorer.exe", "shell:RecycleBinFolder"),
            _ => return Err("Unknown.".into()),
        }
        Ok(())
    }
    #[cfg(target_os = "macos")]
    {
        match what.as_str() {
            "desktop" => {
                spawn!(move || show_desktop_mac(&app));
                Ok(())
            }
            "taskmgr" => crate::win::launch("/System/Applications/Utilities/Activity Monitor.app", ""),
            "settings" => crate::win::launch("/System/Applications/System Settings.app", ""),
            "finder" => crate::win::launch("/System/Library/CoreServices/Finder.app", ""),
            "trash" => {
                let home = std::env::var("HOME").unwrap_or_default();
                crate::win::open_path(&format!("{home}/.Trash"))
            }
            "downloads" => {
                let home = std::env::var("HOME").unwrap_or_default();
                crate::win::open_path(&format!("{home}/Downloads"))
            }
            "quick" => {
                crate::island::open_from_shortcut("ctl");
                Ok(())
            }
            _ => Err("That's for Windows.".into()),
        }
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = what;
        Err("That's for Windows.".into())
    }
}

/// The CatGPT pill: the CatGPT app, its own window (Cat Terminal, chats and what you made),
/// straight away. Right-click opens CatGPT on the island instead.
#[tauri::command]
pub fn appdock_catgpt(app: AppHandle) {
    crate::term::open_hub(&app, None);
}

/// The CatGPT pill's right-click: the island's CatGPT card (the app when the island is off).
#[tauri::command]
pub fn appdock_catgpt_island(app: AppHandle) {
    if crate::island::showing() {
        crate::island::open_from_shortcut("ai");
    } else {
        crate::term::open_hub(&app, Some("captures"));
    }
}

/// The network and the battery, for the right end of the Cat Taskbar.
#[tauri::command]
pub async fn appdock_status() -> crate::taskbar::SysStatus {
    tauri::async_runtime::spawn_blocking(crate::taskbar::status).await.unwrap_or_default()
}

/// "Hide the taskbar" lives in Windows' own settings: open that page.
#[tauri::command]
pub fn appdock_taskbar_settings() -> Result<(), String> {
    #[cfg(windows)]
    {
        crate::win::open_url("ms-settings:taskbar")
    }
    #[cfg(not(windows))]
    {
        Err("That's a Windows setting.".into())
    }
}

/// The tray icons, for the Cat Taskbar's right end and its ^.
#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct TrayInfo {
    /// Cat Key's own tray is running (otherwise the ^ shows Windows' taskbar for a moment).
    pub active: bool,
    pub icons: Vec<crate::systray::TrayIcon>,
}

#[tauri::command]
pub fn appdock_tray() -> TrayInfo {
    TrayInfo { active: crate::systray::active(), icons: crate::systray::list() }
}

/// A click on a tray icon: "left", "right" or "double".
#[tauri::command]
pub fn appdock_tray_click(key: String, what: String) -> Result<(), String> {
    crate::systray::click(&key, &what)
}

/// Files dropped on the litter box: into the Bin (Mac). Returns how many went.
#[tauri::command]
pub async fn appdock_trash(paths: Vec<String>) -> Result<usize, String> {
    #[cfg(target_os = "macos")]
    {
        tauri::async_runtime::spawn_blocking(move || crate::win::to_bin(&paths)).await.map_err(|e| e.to_string())?
    }
    #[cfg(windows)]
    {
        tauri::async_runtime::spawn_blocking(move || crate::finder::to_recycle_bin(&paths).map(|_| paths.len())).await.map_err(|e| e.to_string())?
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = paths;
        Err("Not here.".into())
    }
}

/// Files dropped on an app on the dock: open them with it.
#[tauri::command]
pub fn appdock_open_with(app: String, files: Vec<String>) -> Result<(), String> {
    if files.is_empty() {
        return Ok(());
    }
    #[cfg(target_os = "macos")]
    {
        crate::win::open_with(&app, &files)
    }
    #[cfg(windows)]
    {
        let args = files.iter().map(|f| format!("\"{f}\"")).collect::<Vec<_>>().join(" ");
        crate::win::launch(&app, &args)
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = app;
        Err("Not here.".into())
    }
}

/// The Cat Finder button.
#[tauri::command]
pub fn appdock_finder(app: AppHandle) {
    crate::finder::open(&app, None);
}

/// One of the bar's menus opened (or closed): while it's open, a click anywhere else, or
/// another window coming to the front, closes it (the bar never takes the focus, so the
/// page can't tell by itself).
#[tauri::command]
pub fn appdock_menu(open: bool) {
    let was = MENU_OPEN.swap(open, Ordering::SeqCst);
    #[cfg(windows)]
    if open && !was {
        spawn!(|| unsafe {
            use windows_sys::Win32::Foundation::POINT;
            use windows_sys::Win32::UI::WindowsAndMessaging::{GetAncestor, GetCursorPos, GetForegroundWindow, WindowFromPoint, GA_ROOT};
            let ours = app_handle().and_then(|a| a.get_webview_window("appdock")).and_then(|w| w.hwnd().ok()).map(|h| h.0 as isize).unwrap_or(0);
            let fg0 = GetForegroundWindow() as isize;
            let mut was_down = crate::win::mouse_down();
            let t0 = std::time::Instant::now();
            while MENU_OPEN.load(Ordering::SeqCst) && t0.elapsed().as_secs() < 600 {
                std::thread::sleep(Duration::from_millis(40));
                let down = crate::win::mouse_down() || (windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState(0x02) as u16 & 0x8000) != 0;
                let mut away = GetForegroundWindow() as isize != fg0;
                if down && !was_down {
                    let mut p = POINT { x: 0, y: 0 };
                    GetCursorPos(&mut p);
                    let under = GetAncestor(WindowFromPoint(p), GA_ROOT) as isize;
                    away |= under != ours;
                }
                was_down = down;
                if away {
                    MENU_OPEN.store(false, Ordering::SeqCst);
                    if let Some(app) = app_handle() {
                        let _ = app.emit_to("appdock", "ck://appdock-away", ());
                    }
                    break;
                }
            }
        });
    }
    // A Mac: a click anywhere but the dock (or its menu), or another app coming forward,
    // closes it.
    #[cfg(target_os = "macos")]
    if open && !was {
        spawn!(|| {
            let front0 = crate::win::front_app().map(|(_, p)| p);
            let mut was_down = crate::win::mouse_down();
            let t0 = std::time::Instant::now();
            while MENU_OPEN.load(Ordering::SeqCst) && t0.elapsed().as_secs() < 600 {
                std::thread::sleep(Duration::from_millis(50));
                let down = crate::win::mouse_down();
                let front = crate::win::front_app().map(|(_, p)| p);
                let own = Some(std::process::id() as i32);
                let mut away = front != front0 && front != own;
                if down && !was_down {
                    if let (Some((px, py)), Some((x, y, w, h))) = (crate::mac_switch::pointer(), crate::shape::solid_box("appdock")) {
                        away |= !(px >= x && px <= x + w && py >= y && py <= y + h);
                    }
                }
                was_down = down;
                if away {
                    MENU_OPEN.store(false, Ordering::SeqCst);
                    if let Some(app) = app_handle() {
                        let _ = app.emit_to("appdock", "ck://appdock-away", ());
                    }
                    break;
                }
            }
        });
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    let _ = was;
}

/// The apps pinned to Windows' own taskbar, in its order: its pinned shortcuts, and the
/// Store apps it keeps by their app ID. Read from where Windows keeps them; nothing is
/// changed there.
#[cfg(windows)]
pub fn windows_taskbar_pins() -> Vec<DockPin> {
    let appdata = std::env::var("APPDATA").unwrap_or_default();
    let dir = std::path::Path::new(&appdata).join("Microsoft\\Internet Explorer\\Quick Launch\\User Pinned\\TaskBar");
    let blob = crate::win::reg_binary("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Taskband", "Favorites").unwrap_or_default();
    let hay: Vec<u16> = blob.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
    let find = |needle: &str| -> Option<usize> {
        let n: Vec<u16> = needle.encode_utf16().collect();
        if n.is_empty() || n.len() > hay.len() {
            return None;
        }
        hay.windows(n.len()).position(|w| w.iter().zip(&n).all(|(a, b)| char::from_u32(*a as u32).map(|c| c.to_ascii_lowercase()) == char::from_u32(*b as u32).map(|c| c.to_ascii_lowercase())))
    };
    let mut found: Vec<(usize, DockPin)> = Vec::new();
    if let Ok(rd) = std::fs::read_dir(&dir) {
        for (i, e) in rd.flatten().enumerate() {
            let p = e.path();
            if !p.extension().map(|x| x.eq_ignore_ascii_case("lnk")).unwrap_or(false) {
                continue;
            }
            let Some(mut target) = crate::win::shortcut_target(&p).filter(|t| !t.is_empty()) else { continue };
            // Update.exe (Claude, Discord, Slack…) only starts the app with the shortcut's own
            // arguments: keep the app by its Windows app id (or the shortcut) instead.
            if crate::win::file_name_lower(&target) == "update.exe" {
                let id = crate::win::shortcut_ident(&p).unwrap_or_default();
                target = if id.aumid.is_empty() { p.to_string_lossy().to_string() } else { format!("shell:AppsFolder\\{}", id.aumid) };
            }
            let name = p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
            let file = p.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
            let at = find(&file).unwrap_or(usize::MAX / 2 + i);
            found.push((at, DockPin { path: target, name }));
        }
    }
    if !hay.is_empty() {
        for (name, id) in crate::win::start_apps() {
            if id.contains('!') && !id.contains('\\') {
                if let Some(at) = find(&id) {
                    found.push((at, DockPin { path: format!("shell:AppsFolder\\{id}"), name }));
                }
            }
        }
    }
    found.sort_by_key(|(at, _)| *at);
    let mut out: Vec<DockPin> = Vec::new();
    for (_, p) in found {
        if !out.iter().any(|o| o.path.eq_ignore_ascii_case(&p.path)) {
            out.push(p);
        }
    }
    out
}

/// Where a pin really is now. Windows: apps that update themselves into a new version folder
/// each time (Discord, Gemini, Slack… "app-1.0.9273") — the old folder is deleted, so its
/// pin lost its icon and opened nothing: the newest version's own copy. A Mac: a pin taken
/// from a running app can name the program inside the bundle (…/Discord.app/Contents/MacOS/
/// Discord), which shows a blank icon: the .app itself.
pub fn fresh_pin_path(path: &str) -> String {
    #[cfg(target_os = "macos")]
    if let Some(i) = path.find(".app/") {
        return path[..i + 4].to_string();
    }
    #[cfg(windows)]
    {
        let p = std::path::Path::new(path);
        let (Some(dir), Some(file)) = (p.parent(), p.file_name()) else { return path.to_string() };
        let dir_name = dir.file_name().map(|d| d.to_string_lossy().to_lowercase()).unwrap_or_default();
        let Some(root) = dir.parent() else { return path.to_string() };
        if !dir_name.starts_with("app-") {
            return path.to_string();
        }
        let version = |name: &str| -> Vec<u64> { name.trim_start_matches("app-").split(|c: char| !c.is_ascii_digit()).filter_map(|x| x.parse().ok()).collect() };
        let newest = std::fs::read_dir(root).ok().into_iter().flatten().flatten()
            .filter(|e| e.file_name().to_string_lossy().to_lowercase().starts_with("app-") && e.path().join(file).is_file())
            .max_by(|a, b| version(&a.file_name().to_string_lossy()).cmp(&version(&b.file_name().to_string_lossy())));
        if let Some(n) = newest {
            return n.path().join(file).to_string_lossy().to_string();
        }
    }
    path.to_string()
}

/// Pins that went stale (see fresh_pin_path) point at the app as it is now; on every start.
fn freshen_pins(app: &AppHandle) {
    let state = app.state::<crate::app::AppState>();
    let mut cfg = state.config.lock().unwrap().clone();
    let mut changed = Vec::new();
    for p in cfg.settings.app_dock.pinned.iter_mut() {
        let now = fresh_pin_path(&p.path);
        if now != p.path {
            p.path = now;
            changed.push(p.name.clone());
        }
    }
    if changed.is_empty() {
        return;
    }
    crate::log(&format!("cat taskbar: pins now point at the app as it is today: {}", changed.join(", ")));
    if let Ok(cfg) = crate::app::apply_config(app, cfg) {
        let _ = app.emit("ck://settings", &cfg.settings);
    }
}

/// Update.exe pins → the app by its Windows app id (from the Start menu, by name).
#[cfg(windows)]
fn fix_update_pins(app: &AppHandle) {
    let starts = crate::win::start_apps();
    let state = app.state::<crate::app::AppState>();
    let mut cfg = state.config.lock().unwrap().clone();
    let mut changed = Vec::new();
    for p in cfg.settings.app_dock.pinned.iter_mut() {
        if crate::win::file_name_lower(&p.path) != "update.exe" {
            continue;
        }
        let want = p.name.trim().to_lowercase();
        if let Some((_, id)) = starts.iter().find(|(n, _)| n.trim().to_lowercase() == want) {
            p.path = format!("shell:AppsFolder\\{id}");
            changed.push(p.name.clone());
        }
    }
    if changed.is_empty() {
        return;
    }
    crate::log(&format!("cat taskbar: pins that pointed at Update.exe now open the app itself: {}", changed.join(", ")));
    if let Ok(cfg) = crate::app::apply_config(app, cfg) {
        let _ = app.emit("ck://settings", &cfg.settings);
    }
}

/// Once: the apps pinned to Windows' taskbar join the Cat Taskbar, in Windows' order, ahead
/// of the ones already there.
fn bring_windows_pins(app: &AppHandle) {
    #[cfg(windows)]
    let pins = windows_taskbar_pins();
    // A Mac: the apps kept in Apple's Dock (Finder first, as there).
    #[cfg(target_os = "macos")]
    let pins: Vec<DockPin> = {
        let mut v = vec![DockPin { path: "/System/Library/CoreServices/Finder.app".into(), name: "Finder".into() }];
        for (name, path) in crate::mac_win::apple_dock_apps() {
            if std::path::Path::new(&path).exists() && !v.iter().any(|p| p.path.eq_ignore_ascii_case(&path)) {
                v.push(DockPin { path, name });
            }
        }
        v
    };
    #[cfg(not(any(windows, target_os = "macos")))]
    let pins: Vec<DockPin> = Vec::new();
    let state = app.state::<crate::app::AppState>();
    let mut cfg = state.config.lock().unwrap().clone();
    if cfg.settings.app_dock.windows_pins {
        return;
    }
    let mut merged = pins.clone();
    for p in &cfg.settings.app_dock.pinned {
        if !merged.iter().any(|m| m.path.eq_ignore_ascii_case(&p.path)) {
            merged.push(p.clone());
        }
    }
    crate::log(&format!("cat taskbar: brought over {} apps pinned to the {} ({})", pins.len(), if cfg!(target_os = "macos") { "Dock" } else { "Windows taskbar" }, pins.iter().map(|p| p.name.as_str()).collect::<Vec<_>>().join(", ")));
    cfg.settings.app_dock.pinned = merged;
    cfg.settings.app_dock.windows_pins = true;
    if let Ok(cfg) = crate::app::apply_config(app, cfg) {
        let _ = app.emit("ck://settings", &cfg.settings);
    }
}

/// First start: a few apps everyone has, so the dock isn't empty.
pub fn starter_pins() -> Vec<DockPin> {
    #[cfg(windows)]
    {
        let mut out = Vec::new();
        let win = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
        out.push(DockPin { path: format!("{win}\\explorer.exe"), name: "File Explorer".into() });
        let apps = crate::win::installed_apps();
        for want in ["chrome.exe", "msedge.exe", "firefox.exe", "brave.exe", "arc.exe"] {
            if let Some(a) = apps.iter().find(|a| a.exe.eq_ignore_ascii_case(want)) {
                out.push(DockPin { path: a.path.clone(), name: a.name.clone() });
                break;
            }
        }
        out
    }
    #[cfg(target_os = "macos")]
    {
        let mut out = vec![DockPin { path: "/System/Library/CoreServices/Finder.app".into(), name: "Finder".into() }];
        for (path, name) in [("/Applications/Safari.app", "Safari"), ("/Applications/Google Chrome.app", "Google Chrome"), ("/Applications/Arc.app", "Arc")] {
            if std::path::Path::new(path).exists() {
                out.push(DockPin { path: path.into(), name: name.into() });
                break;
            }
        }
        out
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        Vec::new()
    }
}

/// Show Desktop on a Mac: the other apps hide, and Cat Key's own windows (settings, Cat
/// Finder, the CatGPT hub) go with them; again, and they all come back.
#[cfg(target_os = "macos")]
fn show_desktop_mac(app: &AppHandle) {
    static OWN_HID: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());
    const OWN: [&str; 3] = ["main", "finder", "catgpt-hub"];
    let showing: Vec<&'static str> = OWN
        .into_iter()
        .filter(|l| app.get_webview_window(l).is_some_and(|w| w.is_visible().unwrap_or(false) && !w.is_minimized().unwrap_or(false)))
        .collect();
    let mut hid = OWN_HID.lock().unwrap_or_else(|e| e.into_inner());
    if crate::mac_switch::show_desktop(!showing.is_empty(), !hid.is_empty()) {
        for l in &showing {
            if let Some(w) = app.get_webview_window(l) {
                let _ = w.hide();
            }
        }
        *hid = showing;
    } else {
        for l in hid.drain(..) {
            if let Some(w) = app.get_webview_window(l) {
                let _ = w.show();
            }
        }
    }
}
