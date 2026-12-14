//! The Cat Island: a little black island at the top of the screen, with cat ears. Resting,
//! it shows what's going on (the song playing, a running focus timer, a copy, a drop);
//! rest the pointer on it and it opens into cards: music, the shelf, what you copied and
//! the focus timer. It's one see-through window, clipped to the island itself, so clicks
//! anywhere else reach the app underneath, and it never takes the keyboard. It steps
//! aside while a game or a film fills the screen.

use crate::shape::SeeThrough;
use catkey_core::config::IslandSettings;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

/// The window: room for the open island and its shadow (CSS pixels).
const W: f64 = 640.0;
const H: f64 = 360.0;

static APP: Mutex<Option<AppHandle>> = Mutex::new(None);
static NOW: Mutex<Option<IslandSettings>> = Mutex::new(None);
static HIDDEN: AtomicBool = AtomicBool::new(false);
static WATCHING: AtomicBool = AtomicBool::new(false);
/// A maximized window is in front on the main screen: the island slims to a strip.
static SLIM: AtomicBool = AtomicBool::new(false);
/// The island's computer card is open: read the graphics too (a little more work).
static VITALS: AtomicBool = AtomicBool::new(false);
/// A capture from the island's CatGPT card is under way: the watch leaves the window alone.
static CAPTURE: AtomicBool = AtomicBool::new(false);

pub fn vitals_wanted() -> bool {
    VITALS.load(Ordering::Relaxed)
}

/// The island's computer card opened or closed.
#[tauri::command]
pub fn island_vitals(open: bool) {
    VITALS.store(open, Ordering::Relaxed);
}

pub fn start(app: &AppHandle, s: &IslandSettings) {
    *APP.lock().unwrap() = Some(app.clone());
    crate::media::start(app);
    set_settings(s);
}

fn app_handle() -> Option<AppHandle> {
    APP.lock().ok()?.clone()
}

pub fn settings() -> IslandSettings {
    NOW.lock().ok().and_then(|n| n.clone()).unwrap_or_default()
}

pub fn set_settings(s: &IslandSettings) {
    let before = NOW.lock().unwrap().replace(s.clone());
    let Some(app) = app_handle() else { return };
    let _ = app.emit("ck://island-settings", s);
    if before.as_ref() == Some(s) && app.get_webview_window("island").is_some() == s.on {
        return;
    }
    if s.on {
        show(&app);
        watch();
    } else if let Some(w) = app.get_webview_window("island") {
        VOLUME_READY.store(false, Ordering::SeqCst);
        crate::shape::hide(&w);
    }
}

fn show(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        let w = match app.get_webview_window("island") {
            Some(w) => w,
            None => match build(&app) {
                Some(w) => w,
                None => return,
            },
        };
        place(&w);
        if !HIDDEN.load(Ordering::SeqCst) {
            reveal(&w);
        }
    });
}

fn reveal(w: &WebviewWindow) {
    #[cfg(windows)]
    crate::coach::show_quietly(w);
    #[cfg(target_os = "macos")]
    crate::mac_win::show_quietly(w);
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
    let b = WebviewWindowBuilder::new(app, "island", WebviewUrl::App("island.html".into()))
        .title("Cat Island")
        .inner_size(W, H)
        .decorations(false)
        .see_through()
        .shadow(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .focused(false)
        .visible(false);
    #[cfg(windows)]
    let b = b.disable_drag_drop_handler();
    // A click on the island works straight away, even while you're in another app.
    #[cfg(target_os = "macos")]
    let b = b.accept_first_mouse(true);
    let w = b.build().map_err(|e| crate::log(&format!("island window: {e}"))).ok()?;
    #[cfg(windows)]
    {
        // Buttons take clicks, but the island never takes the keyboard from your app,
        // and it stays out of Alt+Tab. Files dropped on it go onto the shelf.
        crate::dock_drop::tool_window(&w);
        if let Ok(h) = w.hwnd() {
            use windows_sys::Win32::UI::WindowsAndMessaging::{GetWindowLongPtrW, SetWindowLongPtrW, GWL_EXSTYLE, WS_EX_NOACTIVATE};
            unsafe {
                let hwnd = h.0 as windows_sys::Win32::Foundation::HWND;
                let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
                SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex | WS_EX_NOACTIVATE as isize);
            }
        }
        crate::dock_drop::attach(&w);
    }
    // Over the menu bar (in your notch), on every Space and over full-screen apps.
    #[cfg(target_os = "macos")]
    {
        crate::mac_win::set_layer(&w, crate::mac_win::level::OVER_MENU_BAR, crate::mac_win::behavior::EVERYWHERE);
        // Clicks go through until the pointer is over what it draws (see shape.rs).
        let _ = w.set_ignore_cursor_events(true);
    }
    #[cfg(not(windows))]
    w.on_window_event(|e| {
        if let tauri::WindowEvent::DragDrop(ev) = e {
            match ev {
                tauri::DragDropEvent::Enter { .. } => crate::dock::drag_phase("enter", "island"),
                tauri::DragDropEvent::Leave => crate::dock::drag_phase("leave", "island"),
                tauri::DragDropEvent::Drop { paths, .. } => {
                    crate::dock::dropped(paths.iter().map(|p| p.to_string_lossy().to_string()).collect(), String::new());
                    crate::dock::drag_phase("drop", "island");
                }
                _ => {}
            }
        }
    });
    std::thread::sleep(Duration::from_millis(300));
    crate::log("island: window ready");
    Some(w)
}

/// Top centre of the main screen (the island hangs at its very top). On a Mac, right in
/// the notch: centred on it, at the very top, over the menu bar.
pub fn place(w: &WebviewWindow) {
    #[cfg(target_os = "macos")]
    {
        let Some(n) = crate::mac_win::notch() else { return };
        *NOTCH.lock().unwrap() = Some(n);
        let x = (n.x + n.w / 2.0 - W / 2.0).round();
        crate::mac_win::set_frame(w, x, 0.0, W, H);
        let _ = w.emit_to("island", "ck://island-notch", n);
        let w2 = w.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(250));
            crate::shape::moved(&w2);
        });
        return;
    }
    #[allow(unreachable_code)]
    let Some(m) = w.primary_monitor().ok().flatten().or_else(|| w.current_monitor().ok().flatten()) else { return };
    let k = m.scale_factor();
    let (mx, my) = (m.position().x as f64, m.position().y as f64);
    let mw = m.size().width as f64;
    let (wpx, hpx) = (W * k, H * k);
    let x = mx + (mw - wpx) / 2.0;
    let _ = w.set_size(PhysicalSize::new(wpx.round() as u32, hpx.round() as u32));
    let _ = w.set_position(PhysicalPosition::new(x.round() as i32, my.round() as i32));
}

/// While a game or a film fills the screen, the island steps aside (if that's chosen).
fn watch() {
    if WATCHING.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(|| loop {
        std::thread::sleep(Duration::from_millis(900));
        let Some(app) = app_handle() else { continue };
        let s = settings();
        if !s.on || CAPTURE.load(Ordering::SeqCst) {
            VOLUME_READY.store(false, Ordering::SeqCst);
            continue;
        }
        // A new screen arrangement or resolution moves the notch: follow it.
        #[cfg(target_os = "macos")]
        {
            static TICK: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
            // The island's ears beside the notch give way to the menu bar: the app's menus on
            // the left and the menu bar icons on the right keep their room.
            if !HIDDEN.load(Ordering::SeqCst) {
                if let Some(n) = (*NOTCH.lock().unwrap()).filter(|n| n.real) {
                    // Asking the menu bar how much room it has is real work: only when the eyes
                    // and clock are wanted beside the notch.
                    let (l, r) = if s.beside { crate::mac_switch::menu_bar_room(n.x, n.x + n.w, n.h) } else { (Some(0.0), Some(0.0)) };
                    let side = |free: Option<f64>| match free {
                        None => SIDE,
                        Some(f) => {
                            let v = (f - 6.0).clamp(0.0, SIDE).floor();
                            if v < 30.0 { 0.0 } else { v }
                        }
                    };
                    // Resting as wide as the notch unless the eyes and clock are wanted beside it.
                    let now = if s.beside { (side(l), side(r)) } else { (0.0, 0.0) };
                    let mut last = MENU_ROOM.lock().unwrap();
                    if *last != Some(now) {
                        *last = Some(now);
                        if let Some(w) = app.get_webview_window("island") {
                            let _ = w.emit_to("island", "ck://island-room", serde_json::json!({ "l": now.0, "r": now.1 }));
                            let w2 = w.clone();
                            std::thread::spawn(move || {
                                std::thread::sleep(Duration::from_millis(650));
                                crate::shape::moved(&w2);
                            });
                        }
                    }
                }
            }
            if TICK.fetch_add(1, Ordering::Relaxed) % 5 == 4 && !HIDDEN.load(Ordering::SeqCst) {
                let now = crate::mac_win::notch();
                if now.is_some() && now != *NOTCH.lock().unwrap() {
                    if let Some(w) = app.get_webview_window("island") {
                        crate::log("island: the screen changed; back into the notch");
                        place(&w);
                    }
                }
            }
        }
        #[cfg(windows)]
        let full = s.hide_fullscreen && unsafe { crate::coach::full_screen_app() };
        #[cfg(not(windows))]
        let full = false;
        // CatGPT's canvas covers the screen: the island waits behind it (not while you draw
        // over a recording: then the screen is still yours).
        let canvas = !crate::catgpt::annotating() && app.get_webview_window("canvas").map(|w| w.is_visible().unwrap_or(false)).unwrap_or(false);
        let full = full || canvas;
        #[cfg(windows)]
        let slim = s.slim && !full && unsafe { maximized_in_front() };
        #[cfg(not(windows))]
        let slim = false;
        if SLIM.swap(slim, Ordering::SeqCst) != slim {
            let _ = app.emit_to("island", "ck://island-slim", slim);
        }
        VOLUME_READY.store(s.volume && !full && app.get_webview_window("island").is_some(), Ordering::SeqCst);
        if HIDDEN.swap(full, Ordering::SeqCst) != full {
            if let Some(w) = app.get_webview_window("island") {
                if full {
                    crate::shape::hide(&w);
                } else {
                    place(&w);
                    reveal(&w);
                }
            }
        }
    });
}

/// Is the window in front maximized on the main screen (where the island hangs)? Then its
/// tabs and title bar sit right under the island, so the island keeps to a thin strip.
#[cfg(windows)]
pub unsafe fn maximized_in_front() -> bool {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::Graphics::Gdi::{MonitorFromPoint, MonitorFromWindow, MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTOPRIMARY};
    use windows_sys::Win32::System::Threading::GetCurrentProcessId;
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId, IsZoomed};
    let fg = GetForegroundWindow();
    if fg.is_null() || IsZoomed(fg) == 0 {
        return false;
    }
    // Cat Key's own window doesn't count (it's maximized only when you asked for it).
    let mut pid = 0u32;
    GetWindowThreadProcessId(fg, &mut pid);
    if pid == GetCurrentProcessId() {
        return false;
    }
    MonitorFromWindow(fg, MONITOR_DEFAULTTONEAREST) == MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY)
}

/// Is the island slimmed right now? (The page asks when it loads.)
#[tauri::command]
pub fn island_slim() -> bool {
    SLIM.load(Ordering::SeqCst)
}

/// The island's CatGPT card: a screenshot or the canvas with the island out of the picture,
/// or a recording started or stopped.
#[tauri::command]
pub async fn island_catgpt(app: AppHandle, what: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || {
        let w = app.get_webview_window("island");
        let step_aside = what == "shot" || what == "draw" || what == "draw-area" || what == "shot-area" || what == "record-area" || what == "ocr";
        CAPTURE.store(true, Ordering::SeqCst);
        if step_aside {
            if let Some(w) = &w {
                HIDDEN.store(true, Ordering::SeqCst);
                crate::shape::hide(w);
            }
            std::thread::sleep(Duration::from_millis(220));
        }
        let r = crate::catgpt::from_island(&what);
        CAPTURE.store(false, Ordering::SeqCst);
        // The canvas brings the island back when it closes (the watch above); a screenshot now.
        // (Drawing an area that was let go of with Esc opens no canvas: the island comes back.)
        let drawing = what.starts_with("draw") && r.is_ok() && app.get_webview_window("canvas").map(|c| c.is_visible().unwrap_or(false)).unwrap_or(false);
        if step_aside && !drawing {
            HIDDEN.store(false, Ordering::SeqCst);
            if let Some(w) = &w {
                place(w);
                reveal(w);
            }
        }
        r
    })
    .await
    .map_err(|e| e.to_string())?
}

/// The island's CatGPT card: "Open the basket" shows CatGPT in Cat Key's window.
#[tauri::command]
pub fn island_open_catgpt(app: AppHandle) {
    // The CatGPT app (its own window), on what you made.
    crate::term::open_hub(&app, Some("captures"));
}

/// The island is on and on screen.
pub fn showing() -> bool {
    settings().on && !HIDDEN.load(Ordering::SeqCst) && app_handle().and_then(|a| a.get_webview_window("island")).map(|w| w.is_visible().unwrap_or(false)).unwrap_or(false)
}

/// A shortcut opened the island (on a card, if one is named: "music", "amb", "shelf",
/// "clips", "timer", "ai"). Pressed again, it closes.
pub fn open_from_shortcut(tab: &str) {
    let Some(app) = app_handle() else { return };
    if !settings().on || HIDDEN.load(Ordering::SeqCst) {
        return;
    }
    let _ = app.emit_to("island", "ck://island-open", tab.to_string());
}

/// The island's page asks for its settings when it loads.
#[tauri::command]
pub fn island_info() -> IslandSettings {
    settings()
}

/// How far the island reaches past each side of a real notch while it rests (points), when
/// the menu bar has room for it.
#[cfg(target_os = "macos")]
const SIDE: f64 = 52.0;
#[cfg(target_os = "macos")]
static MENU_ROOM: Mutex<Option<(f64, f64)>> = Mutex::new(None);

/// The island's ears beside the notch right now (see watch), for a page that just loaded.
#[tauri::command]
pub fn island_room() -> Option<serde_json::Value> {
    #[cfg(target_os = "macos")]
    {
        let (l, r) = (*MENU_ROOM.lock().unwrap())?;
        Some(serde_json::json!({ "l": l, "r": r }))
    }
    #[cfg(not(target_os = "macos"))]
    None
}

/// The notch the island sits in (Mac): where, how wide and how tall. None on Windows.
#[cfg(target_os = "macos")]
static NOTCH: Mutex<Option<crate::mac_win::Notch>> = Mutex::new(None);

#[tauri::command]
pub fn island_notch() -> Option<serde_json::Value> {
    #[cfg(target_os = "macos")]
    {
        let n = (*NOTCH.lock().unwrap()).or_else(crate::mac_win::notch)?;
        serde_json::to_value(n).ok()
    }
    #[cfg(not(target_os = "macos"))]
    None
}

/// How wide the island is drawn right now (CSS pixels): the recording's controls sit beside it.
static BODY_W: Mutex<f64> = Mutex::new(204.0);

#[tauri::command]
pub fn island_body(app: AppHandle, w: f64) {
    if !(w.is_finite() && w > 0.0) {
        return;
    }
    *BODY_W.lock().unwrap() = w;
    let _ = app.emit_to("rec", "ck://island-body", w);
}

/// Where the island is, when it's showing: its middle and top (physical pixels), how wide
/// it's drawn (CSS pixels), and "notch" or "island".
pub struct Spot {
    pub cx: f64,
    pub top: f64,
    pub width: f64,
    pub style: String,
}

pub fn spot() -> Option<Spot> {
    let s = settings();
    if !s.on || HIDDEN.load(Ordering::SeqCst) {
        return None;
    }
    let w = app_handle()?.get_webview_window("island")?;
    if !w.is_visible().unwrap_or(false) {
        return None;
    }
    let pos = w.outer_position().ok()?;
    let size = w.outer_size().ok()?;
    let width = if SLIM.load(Ordering::SeqCst) { 150.0 } else { *BODY_W.lock().unwrap() };
    Some(Spot { cx: pos.x as f64 + size.width as f64 / 2.0, top: pos.y as f64, width, style: if s.style == "island" { "island".into() } else { "notch".into() } })
}

/// Cat Key has something to say: the island grows to say it, then goes back. False when
/// the island isn't showing (then the app says it its own way).
pub fn notice(kind: &str, text: &str) -> bool {
    let Some(app) = app_handle() else { return false };
    if !settings().on || HIDDEN.load(Ordering::SeqCst) || app.get_webview_window("island").is_none() {
        return false;
    }
    app.emit_to("island", "ck://island-note", serde_json::json!({ "kind": kind, "text": text })).is_ok()
}

/// The little cat on the open island: Cat Key, on your profile.
#[tauri::command]
pub fn island_open_profile(app: AppHandle) {
    crate::app::show_main(&app);
    let _ = app.emit_to("main", "ck://goto", "profile");
}

/// The island's own settings button: open Cat Key on the island's page.
#[tauri::command]
pub fn island_open_settings(app: AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
    let _ = app.emit_to("main", "ck://goto", "island");
}

/// The volume keys go to the island (Windows): it's on screen and you want the volume there.
/// Then the hook keeps the keys from Windows (so its own volume box never shows as well),
/// and the island changes the volume and shows it.
/// Read by the keyboard hook, so it's a single flag (kept up to date by the island's watch):
/// the hook must answer Windows at once, or Windows stops asking it for a while.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn volume_here() -> bool {
    VOLUME_READY.load(Ordering::Relaxed)
}
static VOLUME_READY: AtomicBool = AtomicBool::new(false);

/// A volume key (from the keyboard hook's thread): done on a thread of its own, in order.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn volume_key(vk: u8) {
    use std::sync::mpsc::{channel, Sender};
    static TX: Mutex<Option<Sender<u8>>> = Mutex::new(None);
    let mut g = TX.lock().unwrap();
    if g.is_none() {
        let (tx, rx) = channel::<u8>();
        std::thread::spawn(move || {
            while let Ok(vk) = rx.recv() {
                let (v, muted) = crate::control::volume(None, None);
                let Some(v) = v else { continue };
                // Windows' own steps: two at a time; up or down also unmutes.
                let (v, muted) = match vk {
                    0xAF => crate::control::volume(Some((v + 2).min(100)), Some(false)),
                    0xAE => crate::control::volume(Some(v.saturating_sub(2)), Some(false)),
                    _ => crate::control::volume(None, Some(!muted)),
                };
                if let Some(app) = app_handle() {
                    let _ = app.emit_to("island", "ck://island-volume", serde_json::json!({ "level": v.unwrap_or(0), "muted": muted }));
                }
            }
        });
        *g = Some(tx);
    }
    if let Some(tx) = g.as_ref() {
        let _ = tx.send(vk);
    }
    static SAID: AtomicBool = AtomicBool::new(false);
    if !SAID.swap(true, Ordering::SeqCst) {
        crate::log("island: the volume keys show on the island (Windows' own volume box stays away)");
    }
}

/// A text box on the island was clicked (Ask about it, the web address, a note): let the
/// island take the keyboard for a moment, or (`on` false) give it back. The island normally
/// can't be the window you type into, so your app keeps the keyboard when you click its
/// buttons; that also meant typing only reached its boxes while Cat Key was the app in front.
#[tauri::command]
pub fn island_keys(app: AppHandle, on: bool) {
    let Some(w) = app.get_webview_window("island") else { return };
    #[cfg(windows)]
    {
        let Ok(h) = w.hwnd() else { return };
        use windows_sys::Win32::UI::WindowsAndMessaging::{GetWindowLongPtrW, SetWindowLongPtrW, GWL_EXSTYLE, WS_EX_NOACTIVATE};
        let hwnd = h.0 as windows_sys::Win32::Foundation::HWND;
        unsafe {
            let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            let want = if on { ex & !(WS_EX_NOACTIVATE as isize) } else { ex | WS_EX_NOACTIVATE as isize };
            if want != ex {
                SetWindowLongPtrW(hwnd, GWL_EXSTYLE, want);
            }
        }
        if on {
            let front = crate::win::switch_to(&(hwnd as usize).to_string(), false);
            let _ = w.set_focus();
            crate::log(&format!("island: takes the keyboard for typing (in front: {front})"));
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (w, on);
    }
}
