//! Drift: any window can become a bubble floating on the screen, and back again.
//!
//! The window in front drifts (a shortcut, the little dots at the top of it, or the switcher):
//! it flies into a bubble with its app's icon in the middle, and the window itself is put
//! away (Windows: hidden; a Mac: its app is hidden, the only way macOS allows). The bubble
//! swims: grab it and it follows the pointer on a soft spring, as if through water; let go
//! and it keeps the speed you gave it, slowing down like something floating, and bounces
//! softly off the screen's edges. A click (no drag) and the window flies back out of it.
//!
//! The bubbles move here, at the screen's own rate, by moving their small windows straight
//! (no page work per frame), and the loop stops while they're still: nothing runs for a
//! bubble that's resting.
//!
//! Windows put away are written down, so if Cat Key ever stops without bringing them back,
//! the next start does.

use crate::shape::SeeThrough;
use catkey_core::config::DriftSettings;
use serde::Serialize;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};

static APP: Mutex<Option<AppHandle>> = Mutex::new(None);
static NOW: Mutex<Option<DriftSettings>> = Mutex::new(None);
static BUBBLES: Mutex<Vec<Bubble>> = Mutex::new(Vec::new());
static NEXT: AtomicU32 = AtomicU32::new(1);
static MOVING: AtomicBool = AtomicBool::new(false);
static WATCHING: AtomicBool = AtomicBool::new(false);
static FX_READY: AtomicBool = AtomicBool::new(false);

fn app_handle() -> Option<AppHandle> {
    APP.lock().ok().and_then(|a| a.clone())
}

pub fn settings() -> DriftSettings {
    NOW.lock().ok().and_then(|n| n.clone()).unwrap_or_default()
}

/// A bubble, and the window it holds.
struct Bubble {
    id: u32,
    app: String,
    icon: Option<String>,
    /// Windows: the window. A Mac: its app's process.
    key: i64,
    /// Where the window was (screen pixels on Windows, points on a Mac), for the way back.
    rect: (f64, f64, f64, f64),
    /// A picture of the window as it went (Windows), flown back out on the way back.
    snap: Option<String>,
    /// The bubble's window: its top-left corner, its speed, its side.
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    side: f64,
    grab: Option<Grab>,
}

struct Grab {
    /// The pointer's place on the bubble.
    ox: f64,
    oy: f64,
    /// Where the press was, and when (a press that hardly moves is a click).
    sx: f64,
    sy: f64,
    at: Instant,
    moved: bool,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct BubbleInfo {
    pub id: u32,
    pub app: String,
    pub icon: Option<String>,
    pub opacity: u32,
    pub size: String,
}

/// The bubble's size in CSS pixels, from the setting (the window is a little bigger, for its glow).
fn diameter(s: &DriftSettings) -> f64 {
    match s.size.as_str() {
        "s" => 58.0,
        "l" => 92.0,
        _ => 74.0,
    }
}
const PAD: f64 = 14.0;

pub fn set_settings(s: &DriftSettings) {
    let before = NOW.lock().unwrap().replace(s.clone());
    let Some(app) = app_handle() else { return };
    if !s.on {
        bring_all_back();
    }
    if before.as_ref().map(|b| (b.opacity, b.size.clone())) != Some((s.opacity, s.size.clone())) {
        let _ = app.emit("ck://drift-look", s);
        // A new size: each bubble's window too.
        let side = diameter(s) + PAD * 2.0;
        let ids: Vec<u32> = BUBBLES.lock().unwrap().iter().map(|b| b.id).collect();
        for id in ids {
            if let Some(w) = app.get_webview_window(&format!("drift-{id}")) {
                let _ = w.set_size(tauri::LogicalSize::new(side, side));
                let k = w.scale_factor().unwrap_or(1.0);
                if let Some(b) = BUBBLES.lock().unwrap().iter_mut().find(|b| b.id == id) {
                    b.side = if cfg!(windows) { side * k } else { side };
                }
            }
        }
    }
    watch_dots(&app);
}

pub fn start(app: &AppHandle) {
    *APP.lock().unwrap() = Some(app.clone());
    recover();
    // The bubble's menu (right-click).
    app.on_menu_event(|app, ev| {
        let id = ev.id().as_ref().to_string();
        let Some(rest) = id.strip_prefix("drift:") else { return };
        let (what, n) = rest.split_once(':').unwrap_or((rest, "0"));
        let n: u32 = n.parse().unwrap_or(0);
        let _ = app;
        match what {
            "open" => back(n),
            "close" => close_window(n),
            "all" => bring_all_back(),
            _ => {}
        }
    });
}

// ------------------------------------------------------------------ putting a window away

/// The window in front, and what it is: its handle (or its app's process), its rect, its
/// app's name and icon. None when it's nothing to drift (the desktop, a Cat Key window…).
/// The window in front, quickly (for the dots, many times a second): its handle (or its
/// app's process) and its rect. None for the desktop, the taskbar, Cat Key's own windows.
#[cfg(windows)]
fn front_rect() -> Option<(i64, (f64, f64, f64, f64))> {
    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_EXTENDED_FRAME_BOUNDS};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetClassNameW, GetForegroundWindow, GetWindowLongPtrW, GetWindowRect, GetWindowThreadProcessId, IsIconic, IsWindowVisible, GWL_EXSTYLE, WS_EX_TOOLWINDOW,
    };
    unsafe {
        let h = GetForegroundWindow();
        if h.is_null() || IsIconic(h) != 0 || IsWindowVisible(h) == 0 {
            return None;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(h, &mut pid);
        if pid == std::process::id() || GetWindowLongPtrW(h, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW != 0 {
            return None;
        }
        let mut buf = [0u16; 64];
        let n = GetClassNameW(h, buf.as_mut_ptr(), buf.len() as i32);
        let class = String::from_utf16_lossy(&buf[..n.max(0) as usize]);
        if matches!(class.as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd" | "Windows.UI.Core.CoreWindow" | "TopLevelWindowForOverflowXamlIsland" | "XamlExplorerHostIslandWindow") {
            return None;
        }
        let mut r: RECT = std::mem::zeroed();
        if DwmGetWindowAttribute(h, DWMWA_EXTENDED_FRAME_BOUNDS as u32, &mut r as *mut RECT as *mut _, std::mem::size_of::<RECT>() as u32) != 0 {
            GetWindowRect(h, &mut r);
        }
        let rect = (r.left as f64, r.top as f64, (r.right - r.left) as f64, (r.bottom - r.top) as f64);
        (rect.2 >= 40.0 && rect.3 >= 40.0).then_some((h as i64, rect))
    }
}

#[cfg(target_os = "macos")]
fn front_rect() -> Option<(i64, (f64, f64, f64, f64))> {
    let (_, pid) = crate::win::front_app()?;
    if pid == std::process::id() as i32 {
        return None;
    }
    Some((pid as i64, crate::mac_switch::top_window_of(pid)?))
}

#[cfg(not(any(windows, target_os = "macos")))]
fn front_rect() -> Option<(i64, (f64, f64, f64, f64))> {
    None
}

/// The window in front, and its app's name and icon (once, to drift it).
fn front() -> Option<(i64, (f64, f64, f64, f64), String, Option<String>)> {
    let (key, rect) = front_rect()?;
    let id = if cfg!(windows) { (key as usize).to_string() } else { key.to_string() };
    let item = crate::win::switch_windows().into_iter().find(|i| i.id == id)?;
    #[cfg(windows)]
    let icon = if item.path.is_empty() { crate::win::window_icon(&id) } else { crate::win::icon_data_url(&item.path) };
    #[cfg(not(windows))]
    let icon = if item.path.is_empty() { None } else { crate::win::icon_data_url(&item.path) };
    Some((key, rect, item.app, icon))
}

fn hide_target(key: i64) {
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_HIDE};
        ShowWindow(key as usize as windows_sys::Win32::Foundation::HWND, SW_HIDE);
    }
    #[cfg(target_os = "macos")]
    crate::mac_switch::hide_app(key as i32);
    #[cfg(not(any(windows, target_os = "macos")))]
    let _ = key;
}

/// Bring the window back to the front. False when it's gone (its app closed it).
fn show_target(key: i64) -> bool {
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::UI::WindowsAndMessaging::{IsWindow, ShowWindow, SW_SHOW};
        let h = key as usize as windows_sys::Win32::Foundation::HWND;
        if IsWindow(h) == 0 {
            return false;
        }
        ShowWindow(h, SW_SHOW);
        crate::win::switch_to(&(key as usize).to_string(), false);
        true
    }
    #[cfg(target_os = "macos")]
    {
        crate::mac_switch::switch_to(&key.to_string(), false)
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = key;
        false
    }
}

/// Is the window still there (its app may have closed it while it floated)?
fn alive(key: i64) -> bool {
    #[cfg(windows)]
    unsafe {
        windows_sys::Win32::UI::WindowsAndMessaging::IsWindow(key as usize as windows_sys::Win32::Foundation::HWND) != 0
    }
    #[cfg(target_os = "macos")]
    {
        crate::mac_switch::is_running(key as i32)
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = key;
        false
    }
}

fn b64(bytes: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for c in bytes.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        s.push(T[(n >> 18) as usize & 63] as char);
        s.push(T[(n >> 12) as usize & 63] as char);
        s.push(if c.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        s.push(if c.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    s
}

/// Drift the window in front.
pub fn drift_front() {
    let s = settings();
    if !s.on {
        crate::log("drift: off in settings");
        return;
    }
    let Some(app) = app_handle() else { return };
    let Some((key, rect, name, icon)) = front() else {
        crate::log("drift: nothing in front to drift");
        return;
    };
    if BUBBLES.lock().unwrap().iter().any(|b| b.key == key) {
        return;
    }
    // A picture of it, for the flight (taken while it's still on screen).
    #[cfg(windows)]
    let snap = crate::cg::grab_jpeg((rect.0 as i32, rect.1 as i32, rect.2 as i32, rect.3 as i32), 960, 82).map(|(b, _, _)| format!("data:image/jpeg;base64,{}", b64(&b)));
    #[cfg(not(windows))]
    let snap: Option<String> = None;
    let cx = rect.0 + rect.2 / 2.0;
    let cy = rect.1 + rect.3 / 2.0;
    let Some(scr) = crate::win::screen_at(cx, cy).or_else(|| crate::win::screen_at(rect.0 + 4.0, rect.1 + 4.0)) else { return };
    let k = if cfg!(windows) { scr.scale } else { 1.0 };
    let side = (diameter(&s) + PAD * 2.0) * k;
    // It lands by the right edge, below the bubbles already there.
    let n = BUBBLES.lock().unwrap().len() as f64;
    let w = scr.work;
    let x = w.x + w.w - side - 18.0 * k;
    let y = (w.y + 110.0 * k + n * (side + 6.0 * k)).min(w.y + w.h - side - 18.0 * k);
    let id = NEXT.fetch_add(1, Ordering::SeqCst);
    hide_target(key);
    remember();
    BUBBLES.lock().unwrap().push(Bubble { id, app: name.clone(), icon, key, rect, snap: snap.clone(), x, y, vx: 0.0, vy: 0.0, side, grab: None });
    remember();
    crate::log(&format!("drift: {name} is a bubble now"));
    fly(&app, "in", id, rect, (x, y, side), &scr, snap);
    // The bubble shows as the flight lands in it.
    let a = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(380));
        bubble_window(&a, id, x, y, side);
    });
}

/// The bubble's own small window.
fn bubble_window(app: &AppHandle, id: u32, x: f64, y: f64, side: f64) {
    let label = format!("drift-{id}");
    let k = if cfg!(windows) { crate::win::screen_at(x + side / 2.0, y + side / 2.0).map(|s| s.scale).unwrap_or(1.0) } else { 1.0 };
    let css = side / k;
    let b = WebviewWindowBuilder::new(app, &label, WebviewUrl::App(format!("drift.html?id={id}").into()))
        .title("Drift")
        .inner_size(css, css)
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
    #[cfg(target_os = "macos")]
    let b = b.accept_first_mouse(true);
    let Ok(w) = b.build() else { return };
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
        let _ = w.set_position(tauri::PhysicalPosition::new(x.round() as i32, y.round() as i32));
    }
    #[cfg(not(windows))]
    {
        let _ = w.set_position(tauri::LogicalPosition::new(x, y));
        crate::cg::float_above_all(app, &w, 25);
    }
    let _ = w.show();
}

// ------------------------------------------------------------------ the flight in and out

/// The see-through layer over the screen the flight crosses (made once, then kept hidden).
fn fly(app: &AppHandle, dir: &str, id: u32, rect: (f64, f64, f64, f64), bubble: (f64, f64, f64), scr: &crate::switcher::Screen, snap: Option<String>) {
    let k = if cfg!(windows) { scr.scale } else { 1.0 };
    let f = scr.full;
    let css = |x: f64, y: f64, w: f64, h: f64| serde_json::json!({ "x": (x - f.x) / k, "y": (y - f.y) / k, "w": w / k, "h": h / k });
    let pad = PAD * k;
    let payload = serde_json::json!({
        "dir": dir,
        "id": id,
        "win": css(rect.0, rect.1, rect.2, rect.3),
        "bubble": css(bubble.0 + pad, bubble.1 + pad, bubble.2 - pad * 2.0, bubble.2 - pad * 2.0),
        "snap": snap,
        "icon": BUBBLES.lock().unwrap().iter().find(|b| b.id == id).and_then(|b| b.icon.clone()),
    });
    let w = match app.get_webview_window("drift-fx") {
        Some(w) => w,
        None => {
            FX_READY.store(false, Ordering::SeqCst);
            let b = WebviewWindowBuilder::new(app, "drift-fx", WebviewUrl::App("driftfx.html".into()))
                .title("Drift")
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
            let Ok(w) = b.build() else { return };
            #[cfg(windows)]
            crate::dock_drop::tool_window(&w);
            let _ = w.set_ignore_cursor_events(true);
            w
        }
    };
    #[cfg(windows)]
    {
        let _ = w.set_position(tauri::PhysicalPosition::new(f.x as i32, f.y as i32));
        let _ = w.set_size(tauri::PhysicalSize::new(f.w as u32, f.h as u32));
    }
    #[cfg(not(windows))]
    {
        let _ = w.set_position(tauri::LogicalPosition::new(f.x, f.y));
        let _ = w.set_size(tauri::LogicalSize::new(f.w, f.h));
        crate::cg::float_above_all(app, &w, 26);
    }
    let _ = w.set_ignore_cursor_events(true);
    let a = app.clone();
    std::thread::spawn(move || {
        // A first flight waits for its page (once).
        let t0 = Instant::now();
        while !FX_READY.load(Ordering::SeqCst) && t0.elapsed() < Duration::from_millis(1500) {
            std::thread::sleep(Duration::from_millis(15));
        }
        if let Some(w) = a.get_webview_window("drift-fx") {
            let _ = w.show();
        }
        let _ = a.emit_to("drift-fx", "ck://drift-fly", payload);
    });
}

#[tauri::command]
pub fn drift_fx_ready() {
    FX_READY.store(true, Ordering::SeqCst);
}

/// The flight landed: the layer goes away.
#[tauri::command]
pub fn drift_fx_done(app: AppHandle) {
    if let Some(w) = app.get_webview_window("drift-fx") {
        let _ = w.hide();
    }
}

/// A bubble back to its window: the window flies out of it.
fn back(id: u32) {
    let Some(app) = app_handle() else { return };
    let Some(b) = take(id) else { return };
    remember();
    let _ = app.emit_to(format!("drift-{id}").as_str(), "ck://drift-burst", ());
    if !alive(b.key) {
        crate::log(&format!("drift: {} was closed while it floated", b.app));
        close_bubble(&app, id, 180);
        return;
    }
    if let Some(scr) = crate::win::screen_at(b.rect.0 + b.rect.2 / 2.0, b.rect.1 + b.rect.3 / 2.0).or_else(|| crate::win::screen_at(b.x, b.y)) {
        // The flight back starts from where the bubble is (on its screen).
        fly(&app, "out", id, b.rect, (b.x, b.y, b.side), &scr, b.snap.clone());
    }
    close_bubble(&app, id, 150);
    let key = b.key;
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(300));
        show_target(key);
    });
}

fn close_bubble(app: &AppHandle, id: u32, after_ms: u64) {
    let a = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(after_ms));
        if let Some(w) = a.get_webview_window(&format!("drift-{id}")) {
            let _ = w.close();
        }
    });
}

fn take(id: u32) -> Option<Bubble> {
    let mut g = BUBBLES.lock().unwrap();
    let i = g.iter().position(|b| b.id == id)?;
    Some(g.remove(i))
}

/// Close the window a bubble holds (it can still ask to save: it comes back to ask).
fn close_window(id: u32) {
    let Some(app) = app_handle() else { return };
    let Some(b) = take(id) else { return };
    remember();
    let _ = app.emit_to(format!("drift-{id}").as_str(), "ck://drift-burst", ());
    close_bubble(&app, id, 180);
    #[cfg(windows)]
    {
        show_target(b.key);
        crate::win::switch_close(&(b.key as usize).to_string());
    }
    #[cfg(not(windows))]
    {
        show_target(b.key);
        let _ = b;
    }
}

pub fn bring_all_back() {
    let ids: Vec<u32> = BUBBLES.lock().unwrap().iter().map(|b| b.id).collect();
    for id in ids {
        back(id);
        std::thread::sleep(Duration::from_millis(60));
    }
}

// ------------------------------------------------------------------ swimming

/// The pointer went down on a bubble: it follows it until the button comes up.
#[tauri::command]
pub fn drift_grab(id: u32) {
    let Some((px, py)) = crate::win::pointer() else { return };
    {
        let mut g = BUBBLES.lock().unwrap();
        let Some(b) = g.iter_mut().find(|b| b.id == id) else { return };
        b.grab = Some(Grab { ox: px - b.x, oy: py - b.y, sx: px, sy: py, at: Instant::now(), moved: false });
    }
    swim();
}

fn swim() {
    if MOVING.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(|| {
        let mut last = Instant::now();
        loop {
            std::thread::sleep(Duration::from_millis(if cfg!(windows) { 7 } else { 14 }));
            let dt = last.elapsed().as_secs_f64().clamp(0.001, 0.05);
            last = Instant::now();
            let pointer = crate::win::pointer();
            let down = crate::win::mouse_down();
            let mut clicked = Vec::new();
            let mut moves: Vec<(u32, f64, f64)> = Vec::new();
            let busy = {
                let mut g = BUBBLES.lock().unwrap();
                let mut busy = false;
                for b in g.iter_mut() {
                    let (x0, y0) = (b.x, b.y);
                    if let Some(gr) = b.grab.as_mut() {
                        busy = true;
                        let (px, py) = pointer.unwrap_or((gr.sx, gr.sy));
                        if (px - gr.sx).hypot(py - gr.sy) > 5.0 {
                            gr.moved = true;
                        }
                        // A soft magnet: the bubble is pulled to the pointer, a touch behind.
                        let (tx, ty) = (px - gr.ox, py - gr.oy);
                        let (kk, damp) = (420.0, 30.0);
                        b.vx += ((tx - b.x) * kk - b.vx * damp) * dt;
                        b.vy += ((ty - b.y) * kk - b.vy * damp) * dt;
                        b.x += b.vx * dt;
                        b.y += b.vy * dt;
                        if !down {
                            if !gr.moved && gr.at.elapsed() < Duration::from_millis(500) {
                                clicked.push(b.id);
                                b.vx = 0.0;
                                b.vy = 0.0;
                            }
                            b.grab = None;
                            // Thrown: keep the speed, within reason.
                            let sp = b.vx.hypot(b.vy);
                            let max = 5200.0;
                            if sp > max {
                                b.vx *= max / sp;
                                b.vy *= max / sp;
                            }
                        }
                    } else {
                        // Water: it slows down smoothly.
                        let drag = (-2.6 * dt).exp();
                        b.vx *= drag;
                        b.vy *= drag;
                        b.x += b.vx * dt;
                        b.y += b.vy * dt;
                    }
                    // The edges: it can sit right at them (a little past), and bounces off softly.
                    if let Some(scr) = crate::win::screen_at(b.x + b.side / 2.0, b.y + b.side / 2.0) {
                        let f = scr.full;
                        let out = b.side * 0.28;
                        let (l, t, r, bot) = (f.x - out, f.y - out, f.x + f.w - b.side + out, f.y + f.h - b.side + out);
                        if b.grab.is_none() {
                            if b.x < l {
                                b.x = l;
                                b.vx = -b.vx * 0.35;
                            }
                            if b.x > r {
                                b.x = r;
                                b.vx = -b.vx * 0.35;
                            }
                            if b.y < t {
                                b.y = t;
                                b.vy = -b.vy * 0.35;
                            }
                            if b.y > bot {
                                b.y = bot;
                                b.vy = -b.vy * 0.35;
                            }
                        }
                    }
                    if b.grab.is_none() && b.vx.hypot(b.vy) < 8.0 {
                        b.vx = 0.0;
                        b.vy = 0.0;
                    } else {
                        busy = true;
                    }
                    if (b.x - x0).abs() > 0.2 || (b.y - y0).abs() > 0.2 {
                        moves.push((b.id, b.x, b.y));
                    }
                }
                busy
            };
            if let Some(app) = app_handle() {
                for (id, x, y) in moves {
                    place(&app, id, x, y);
                }
            }
            for id in clicked {
                back(id);
            }
            if !busy {
                MOVING.store(false, Ordering::SeqCst);
                // A grab that came in just as it stopped.
                if BUBBLES.lock().unwrap().iter().any(|b| b.grab.is_some()) && !MOVING.swap(true, Ordering::SeqCst) {
                    continue;
                }
                return;
            }
        }
    });
}

/// Move a bubble's window (straight to Windows, no page work).
fn place(app: &AppHandle, id: u32, x: f64, y: f64) {
    let Some(w) = app.get_webview_window(&format!("drift-{id}")) else { return };
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{SetWindowPos, SWP_NOACTIVATE, SWP_NOSIZE, SWP_NOZORDER};
        if let Ok(h) = w.hwnd() {
            unsafe {
                SetWindowPos(h.0 as windows_sys::Win32::Foundation::HWND, std::ptr::null_mut(), x.round() as i32, y.round() as i32, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
            }
        }
    }
    #[cfg(not(windows))]
    {
        let _ = w.set_position(tauri::LogicalPosition::new(x, y));
    }
}

// ------------------------------------------------------------------ the bubble's page

#[tauri::command]
pub fn drift_info(id: u32) -> Option<BubbleInfo> {
    let s = settings();
    BUBBLES.lock().unwrap().iter().find(|b| b.id == id).map(|b| BubbleInfo { id, app: b.app.clone(), icon: b.icon.clone(), opacity: s.opacity, size: s.size.clone() })
}

/// Right-click on a bubble: its menu.
#[tauri::command]
pub fn drift_menu(app: AppHandle, id: u32) {
    use tauri::menu::{MenuBuilder, MenuItemBuilder, PredefinedMenuItem};
    let Some(w) = app.get_webview_window(&format!("drift-{id}")) else { return };
    let name = BUBBLES.lock().unwrap().iter().find(|b| b.id == id).map(|b| b.app.clone()).unwrap_or_default();
    let many = BUBBLES.lock().unwrap().len() > 1;
    let mut m = MenuBuilder::new(&app)
        .item(&MenuItemBuilder::with_id(format!("drift:open:{id}"), format!("Bring {name} back")).build(&app).unwrap())
        .item(&MenuItemBuilder::with_id(format!("drift:close:{id}"), if cfg!(windows) { "Close the window" } else { "Show it to close" }).build(&app).unwrap());
    if many {
        m = m.item(&PredefinedMenuItem::separator(&app).unwrap()).item(&MenuItemBuilder::with_id("drift:all:0", "Bring them all back").build(&app).unwrap());
    }
    if let Ok(menu) = m.build() {
        let _ = w.popup_menu(&menu);
    }
}

/// From a shortcut, the dots, or the switcher.
#[tauri::command]
pub fn drift_now() {
    std::thread::spawn(drift_front);
}

#[tauri::command]
pub fn drift_all_back() {
    std::thread::spawn(bring_all_back);
}

#[tauri::command]
pub fn drift_count() -> usize {
    BUBBLES.lock().unwrap().len()
}

// ------------------------------------------------------------------ never lose a window

fn note_file() -> Option<std::path::PathBuf> {
    let app = app_handle()?;
    Some(app.path().app_data_dir().ok()?.join("drift.json"))
}

/// Write down the windows that are put away.
fn remember() {
    let keys: Vec<i64> = BUBBLES.lock().unwrap().iter().map(|b| b.key).collect();
    if let Some(p) = note_file() {
        let _ = std::fs::write(p, serde_json::to_string(&keys).unwrap_or_default());
    }
}

/// At start: any window left put away (Cat Key stopped while it floated) comes back.
fn recover() {
    let Some(p) = note_file() else { return };
    let Ok(text) = std::fs::read_to_string(&p) else { return };
    let keys: Vec<i64> = serde_json::from_str(&text).unwrap_or_default();
    for k in &keys {
        if alive(*k) {
            show_target(*k);
        }
    }
    if !keys.is_empty() {
        crate::log(&format!("drift: brought back {} window(s) left as bubbles", keys.len()));
    }
    let _ = std::fs::remove_file(p);
}

/// Cat Key is quitting: every window comes back first.
pub fn stop() {
    let keys: Vec<i64> = BUBBLES.lock().unwrap().drain(..).map(|b| b.key).collect();
    for k in keys {
        show_target(k);
    }
    if let Some(p) = note_file() {
        let _ = std::fs::remove_file(p);
    }
}

// ------------------------------------------------------------------ the dots on the window in front

/// Little dots at the top of the window in front (where its title bar is quiet: left of
/// Windows' buttons, the middle on a Mac). They show while the pointer is near them; a
/// click drifts the window. Nothing shows over full-screen apps.
fn watch_dots(app: &AppHandle) {
    if WATCHING.swap(true, Ordering::SeqCst) {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        let mut shown_at: Option<(i32, i32)> = None;
        let mut near_since: Option<Instant> = None;
        let mut away_since: Option<Instant> = None;
        loop {
            std::thread::sleep(Duration::from_millis(110));
            let s = settings();
            let want = if s.on && s.dots { dots_spot() } else { None };
            let pointer = crate::win::pointer();
            // Anywhere on the window's top bar (its title, its tabs): the button shows.
            let near = match (want, pointer) {
                (Some((_, y, k, left, right)), Some((px, py))) => px >= left && px <= right && py >= y - 8.0 * k && py <= y + 34.0 * k,
                _ => false,
            };
            if near {
                away_since = None;
                let since = *near_since.get_or_insert_with(Instant::now);
                if since.elapsed() > Duration::from_millis(160) {
                    if let Some((x, y, k, _, _)) = want {
                        let spot = ((x - BTN_W / 2.0 * k).round() as i32, y.round() as i32);
                        if shown_at != Some(spot) {
                            show_dots(&app, spot, k);
                            shown_at = Some(spot);
                        }
                    }
                }
            } else {
                near_since = None;
                // The pointer may be on the dots themselves (just above the spot).
                let on_dots = matches!((shown_at, pointer), (Some((x, y)), Some((px, py))) if px >= x as f64 - 6.0 && px <= x as f64 + BTN_W * 2.0 + 6.0 && py >= y as f64 - 6.0 && py <= y as f64 + BTN_H * 2.0);
                if shown_at.is_some() && !on_dots {
                    let since = *away_since.get_or_insert_with(Instant::now);
                    if since.elapsed() > Duration::from_millis(350) {
                        if let Some(w) = app.get_webview_window("drift-dots") {
                            let _ = w.hide();
                        }
                        shown_at = None;
                    }
                }
            }
        }
    });
}

/// The bubble button's size (CSS pixels).
const BTN_W: f64 = 76.0;
const BTN_H: f64 = 24.0;

/// Where the bubble button goes on the window in front: (x of its middle, y of its top, scale,
/// the window's left and right edges).
fn dots_spot() -> Option<(f64, f64, f64, f64, f64)> {
    #[cfg(windows)]
    {
        let (_, r) = front_rect()?;
        let scr = crate::win::screen_at(r.0 + r.2 / 2.0, r.1 + 4.0)?;
        let f = scr.full;
        // Full screen (a game, a film): nothing.
        if r.0 <= f.x + 1.0 && r.1 <= f.y + 1.0 && r.2 >= f.w - 2.0 && r.3 >= f.h - 2.0 {
            return None;
        }
        let k = scr.scale;
        // Left of the minimise, maximise and close buttons.
        let x = r.0 + r.2 - 210.0 * k;
        if x < r.0 + 120.0 * k {
            return None;
        }
        Some((x, r.1.max(f.y) + 3.0 * k, k, r.0, r.0 + r.2))
    }
    #[cfg(target_os = "macos")]
    {
        let (_, r) = front_rect()?;
        if r.2 < 260.0 {
            return None;
        }
        Some((r.0 + r.2 / 2.0, r.1 + 3.0, 1.0, r.0, r.0 + r.2))
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    None
}

fn show_dots(app: &AppHandle, spot: (i32, i32), k: f64) {
    let w = match app.get_webview_window("drift-dots") {
        Some(w) => w,
        None => {
            let b = WebviewWindowBuilder::new(app, "drift-dots", WebviewUrl::App("drift.html?dots=1".into()))
                .title("Drift")
                .inner_size(BTN_W, BTN_H)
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
            #[cfg(target_os = "macos")]
            let b = b.accept_first_mouse(true);
            let Ok(w) = b.build() else { return };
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
            #[cfg(target_os = "macos")]
            crate::cg::float_above_all(app, &w, 25);
            w
        }
    };
    let _ = k;
    #[cfg(windows)]
    let _ = w.set_position(tauri::PhysicalPosition::new(spot.0, spot.1));
    #[cfg(not(windows))]
    let _ = w.set_position(tauri::LogicalPosition::new(spot.0 as f64, spot.1 as f64));
    let _ = w.show();
}

/// The dots were clicked: drift the window they sit on.
#[tauri::command]
pub fn drift_dots_click(app: AppHandle) {
    if let Some(w) = app.get_webview_window("drift-dots") {
        let _ = w.hide();
    }
    std::thread::spawn(drift_front);
}
