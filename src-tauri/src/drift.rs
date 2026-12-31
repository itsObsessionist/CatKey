//! Drift: any window can become a bubble floating on the screen, and back again.
//!
//! The window in front drifts (a shortcut, the little dots at the top of it, or the switcher):
//! it flies into a bubble with its app's icon in the middle, and the window itself is put
//! away (Windows: minimised, so the taskbar and Alt+Tab still have it; a Mac: its app is
//! hidden, the only way macOS allows, so the Dock and Cmd+Tab still have it). Opened again any
//! of those ways, its bubble goes. The bubble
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
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU32, Ordering};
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
/// The window the Drift button sits on (a click drifts that one, whatever has the focus).
static DOTS_ON: AtomicI64 = AtomicI64::new(0);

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
    /// Windows: the window's invisible border round what you see (left, top, right, bottom).
    border: (f64, f64, f64, f64),
    /// When it became a bubble (it isn't checked for being reopened elsewhere at once).
    born: Instant,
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
    watch_bubbles();
    // The bubble's menu (right-click).
    app.on_menu_event(|app, ev| {
        let id = ev.id().as_ref().to_string();
        let Some(rest) = id.strip_prefix("drift:") else { return };
        let (what, n) = rest.split_once(':').unwrap_or((rest, "0"));
        let n: u32 = n.parse().unwrap_or(0);
        let _ = app;
        match what {
            "open" => back(n),
            "there" => back_as(n, Some(false)),
            "beside" => back_as(n, Some(true)),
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

/// A given window (the one the Drift button sits on): its rect, if it can drift.
#[cfg(windows)]
fn rect_of(key: i64) -> Option<(f64, f64, f64, f64)> {
    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_EXTENDED_FRAME_BOUNDS};
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetWindowRect, IsIconic, IsWindow, IsWindowVisible};
    unsafe {
        let h = key as usize as windows_sys::Win32::Foundation::HWND;
        if IsWindow(h) == 0 || IsIconic(h) != 0 || IsWindowVisible(h) == 0 {
            return None;
        }
        let mut r: RECT = std::mem::zeroed();
        if DwmGetWindowAttribute(h, DWMWA_EXTENDED_FRAME_BOUNDS as u32, &mut r as *mut RECT as *mut _, std::mem::size_of::<RECT>() as u32) != 0 {
            GetWindowRect(h, &mut r);
        }
        let rect = (r.left as f64, r.top as f64, (r.right - r.left) as f64, (r.bottom - r.top) as f64);
        (rect.2 >= 40.0 && rect.3 >= 40.0).then_some(rect)
    }
}

#[cfg(target_os = "macos")]
fn rect_of(key: i64) -> Option<(f64, f64, f64, f64)> {
    crate::mac_switch::top_window_of(key as i32)
}

#[cfg(not(any(windows, target_os = "macos")))]
fn rect_of(_key: i64) -> Option<(f64, f64, f64, f64)> {
    None
}

/// Windows: the invisible border Windows keeps round a window (what GetWindowRect counts and
/// you don't see), as left, top, right, bottom.
fn border_of(key: i64) -> (f64, f64, f64, f64) {
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::Foundation::RECT;
        use windows_sys::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_EXTENDED_FRAME_BOUNDS};
        use windows_sys::Win32::UI::WindowsAndMessaging::GetWindowRect;
        let h = key as usize as windows_sys::Win32::Foundation::HWND;
        let mut wr: RECT = std::mem::zeroed();
        let mut fr: RECT = std::mem::zeroed();
        if GetWindowRect(h, &mut wr) != 0
            && DwmGetWindowAttribute(h, DWMWA_EXTENDED_FRAME_BOUNDS as u32, &mut fr as *mut RECT as *mut _, std::mem::size_of::<RECT>() as u32) == 0
            && fr.right > fr.left
        {
            return ((fr.left - wr.left) as f64, (fr.top - wr.top) as f64, (wr.right - fr.right) as f64, (wr.bottom - fr.bottom) as f64);
        }
    }
    let _ = key;
    (0.0, 0.0, 0.0, 0.0)
}

/// The window to drift (the one in front, or a given one), and its app's name and icon.
fn front(want: Option<i64>) -> Option<(i64, (f64, f64, f64, f64), String, Option<String>)> {
    let (key, rect) = match want {
        Some(k) if k != 0 => (k, rect_of(k)?),
        _ => front_rect()?,
    };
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
        use windows_sys::Win32::UI::WindowsAndMessaging::{IsIconic, IsWindowVisible, ShowWindow, SW_HIDE, SW_SHOWMINNOACTIVE};
        let h = key as usize as windows_sys::Win32::Foundation::HWND;
        // Out of sight at once (no shrinking down to the taskbar: the flight into the bubble
        // is the animation), then minimised, so its taskbar button and Alt+Tab still have it.
        ShowWindow(h, SW_HIDE);
        ShowWindow(h, SW_SHOWMINNOACTIVE);
        if IsIconic(h) == 0 && IsWindowVisible(h) != 0 {
            crate::log("drift: Windows didn't let the window be tucked away (it's still showing)");
        }
    }
    #[cfg(target_os = "macos")]
    crate::mac_switch::hide_app(key as i32);
    #[cfg(not(any(windows, target_os = "macos")))]
    let _ = key;
}

/// Bring the window back to the front. False when it's gone (its app closed it).
fn show_target(key: i64) -> bool {
    show_target_at(key, None)
}

/// Bring the window back, where it was (snapped or maximised as it was, too), or at a given
/// place (Windows: what you see of it, in screen pixels, with its invisible border).
fn show_target_at(key: i64, at: Option<((f64, f64, f64, f64), (f64, f64, f64, f64))>) -> bool {
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::Graphics::Gdi::{GetMonitorInfoW, MonitorFromRect, MONITORINFO, MONITOR_DEFAULTTONEAREST};
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            GetWindowPlacement, IsIconic, IsWindow, IsWindowVisible, IsZoomed, SetWindowPlacement, ShowWindow, SW_HIDE, SW_RESTORE, SW_SHOW, SW_SHOWNORMAL, WINDOWPLACEMENT,
            WPF_RESTORETOMAXIMIZED,
        };
        let h = key as usize as windows_sys::Win32::Foundation::HWND;
        if IsWindow(h) == 0 {
            return false;
        }
        let iconic = IsIconic(h) != 0;
        let mut wp: WINDOWPLACEMENT = std::mem::zeroed();
        wp.length = std::mem::size_of::<WINDOWPLACEMENT>() as u32;
        let have = GetWindowPlacement(h, &mut wp) != 0;
        let maxed = if iconic { have && wp.flags & WPF_RESTORETOMAXIMIZED != 0 } else { IsZoomed(h) != 0 };
        match at {
            // Somewhere new (a maximised one comes back maximised, where it was).
            Some((r, (l, t, rr, bb))) if have && !maxed => {
                let outer = windows_sys::Win32::Foundation::RECT {
                    left: (r.0 - l).round() as i32,
                    top: (r.1 - t).round() as i32,
                    right: (r.0 + r.2 + rr).round() as i32,
                    bottom: (r.1 + r.3 + bb).round() as i32,
                };
                // The placement is in the screen's work area's own pixels (a taskbar at the top or
                // the left moves them).
                let mut mi: MONITORINFO = std::mem::zeroed();
                mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
                let (dx, dy) = if GetMonitorInfoW(MonitorFromRect(&outer, MONITOR_DEFAULTTONEAREST), &mut mi) != 0 {
                    (mi.rcWork.left - mi.rcMonitor.left, mi.rcWork.top - mi.rcMonitor.top)
                } else {
                    (0, 0)
                };
                wp.rcNormalPosition = windows_sys::Win32::Foundation::RECT { left: outer.left - dx, top: outer.top - dy, right: outer.right - dx, bottom: outer.bottom - dy };
                if iconic {
                    ShowWindow(h, SW_HIDE);
                }
                wp.flags = 0;
                wp.showCmd = SW_SHOWNORMAL as u32;
                SetWindowPlacement(h, &wp);
            }
            _ if iconic => {
                // Straight back where it was (no growing up out of the taskbar).
                ShowWindow(h, SW_HIDE);
                ShowWindow(h, SW_RESTORE);
            }
            _ if IsWindowVisible(h) == 0 => {
                ShowWindow(h, SW_SHOW);
            }
            _ => {}
        }
        crate::win::switch_to(&(key as usize).to_string(), false);
        true
    }
    #[cfg(target_os = "macos")]
    {
        let shown = crate::mac_switch::switch_to(&key.to_string(), false);
        if let Some((r, _)) = at {
            // A Mac moves an app's window once it shows.
            std::thread::sleep(Duration::from_millis(120));
            crate::mac_switch::move_app_window(key as i32, r.0, r.1, r.2, r.3);
        }
        shown
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = (key, at);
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
    drift_window(None);
}

/// Drift a window: the one in front, or a given one (the one the Drift button sits on).
fn drift_window(want: Option<i64>) {
    let s = settings();
    if !s.on {
        crate::log("drift: off in settings");
        return;
    }
    let Some(app) = app_handle() else { return };
    let Some((key, rect, name, icon)) = front(want) else {
        crate::log(&format!("drift: nothing {} to drift", if want.is_some() { "under the Drift button" } else { "in front" }));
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
    let border = border_of(key);
    hide_target(key);
    remember();
    BUBBLES.lock().unwrap().push(Bubble { id, app: name.clone(), icon, key, rect, snap: snap.clone(), x, y, vx: 0.0, vy: 0.0, side, grab: None, border, born: Instant::now() });
    remember();
    crate::log(&format!("drift: {name} is a bubble now"));
    fly(&app, "in", id, rect, (x, y, side), &scr, snap);
    // The bubble shows as the flight lands in it.
    let a = app.clone();
    spawn!(move || {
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
        .additional_browser_args(crate::WEB_ARGS)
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
    let w = match b.build() {
        Ok(w) => w,
        Err(e) => {
            crate::log(&format!("drift: the bubble's window didn't open ({e})"));
            return;
        }
    };
    #[cfg(windows)]
    {
        // Its shape from here: a circle round the bubble (and its glow), never nothing.
        let d = diameter(&settings()) + 10.0;
        crate::shape::circle(&w, (css - d) / 2.0, (css - d) / 2.0, d);
        crate::log(&format!("drift: bubble {id} at {:.0},{:.0}, {:.0} pixels across", x, y, side));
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
    // Shown without taking the focus from the window you're in (Windows: on top of
    // everything, topmost windows too).
    #[cfg(windows)]
    crate::coach::show_quietly(&w);
    #[cfg(not(windows))]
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
        .additional_browser_args(crate::WEB_ARGS)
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
    spawn!(move || {
        // A first flight waits for its page (once).
        let t0 = Instant::now();
        while !FX_READY.load(Ordering::SeqCst) && t0.elapsed() < Duration::from_millis(1500) {
            std::thread::sleep(Duration::from_millis(15));
        }
        if let Some(w) = a.get_webview_window("drift-fx") {
            #[cfg(windows)]
            crate::coach::show_quietly(&w);
            #[cfg(not(windows))]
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
        #[cfg(windows)]
        crate::coach::hide_quietly(&w);
        #[cfg(not(windows))]
        let _ = w.hide();
    }
}

/// A bubble back to its window: the window flies out of it, where it was or next to the
/// bubble (the setting, unless the menu said which).
fn back(id: u32) {
    back_as(id, None);
}

fn back_as(id: u32, beside: Option<bool>) {
    let Some(app) = app_handle() else { return };
    let Some(mut b) = take(id) else { return };
    let beside = beside.unwrap_or_else(|| settings().open == "beside");
    let mut at = None;
    if beside {
        if let Some(r) = beside_rect(&b) {
            b.rect = r;
            at = Some((r, b.border));
        }
    }
    crate::log(&format!("drift: {} comes back {}", b.app, if at.is_some() { "next to its bubble" } else { "where it was" }));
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
    spawn!(move || {
        std::thread::sleep(Duration::from_millis(300));
        show_target_at(key, at);
    });
}

/// Next to the bubble, on the side of it with the most room, at the window's own size (as
/// much of it as fits).
fn beside_rect(b: &Bubble) -> Option<(f64, f64, f64, f64)> {
    let scr = crate::win::screen_at(b.x + b.side / 2.0, b.y + b.side / 2.0)?;
    let k = if cfg!(windows) { scr.scale } else { 1.0 };
    let wa = scr.work;
    let gap = 12.0 * k;
    let w = b.rect.2.min(wa.w * 0.92);
    let h = b.rect.3.min(wa.h * 0.92);
    let (bx, by, s) = (b.x, b.y, b.side);
    let room = [
        ("right", wa.x + wa.w - (bx + s)),
        ("left", bx - wa.x),
        ("down", wa.y + wa.h - (by + s)),
        ("up", by - wa.y),
    ];
    let &(side, space) = room.iter().max_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))?;
    // As big as it was, or as big as fits on that side (it never covers the bubble).
    let fit = (space - gap).max(160.0 * k);
    let (w, h) = if matches!(side, "right" | "left") { (w.min(fit), h) } else { (w, h.min(fit)) };
    let (cx, cy) = (bx + s / 2.0, by + s / 2.0);
    let (mut x, mut y) = match side {
        "right" => (bx + s + gap, cy - h / 2.0),
        "left" => (bx - gap - w, cy - h / 2.0),
        "down" => (cx - w / 2.0, by + s + gap),
        _ => (cx - w / 2.0, by - gap - h),
    };
    x = x.max(wa.x).min(wa.x + wa.w - w);
    y = y.max(wa.y).min(wa.y + wa.h - h);
    Some((x, y, w, h))
}

/// Every bubble floats over everything (other always-on-top windows too), and goes when its
/// window came back some other way: the switcher, the taskbar or the Dock, the app itself.
fn watch_bubbles() {
    static ON: AtomicBool = AtomicBool::new(false);
    if ON.swap(true, Ordering::SeqCst) {
        return;
    }
    spawn!(|| {
        let mut n = 0u32;
        loop {
            std::thread::sleep(Duration::from_millis(350));
            n = n.wrapping_add(1);
            let list: Vec<(u32, i64, String, Instant)> = BUBBLES.lock().unwrap().iter().map(|b| (b.id, b.key, b.app.clone(), b.born)).collect();
            if list.is_empty() {
                continue;
            }
            let Some(app) = app_handle() else { continue };
            for (id, key, name, born) in list {
                if born.elapsed() < Duration::from_millis(1500) {
                    continue;
                }
                if !alive(key) {
                    if take(id).is_some() {
                        remember();
                        crate::log(&format!("drift: {name} was closed while it floated"));
                        let _ = app.emit_to(format!("drift-{id}").as_str(), "ck://drift-burst", ());
                        close_bubble(&app, id, 180);
                    }
                    continue;
                }
                #[cfg(windows)]
                let reopened = unsafe {
                    use windows_sys::Win32::UI::WindowsAndMessaging::{IsIconic, IsWindowVisible};
                    let h = key as usize as windows_sys::Win32::Foundation::HWND;
                    IsWindowVisible(h) != 0 && IsIconic(h) == 0
                };
                #[cfg(target_os = "macos")]
                let reopened = !crate::mac_switch::is_hidden(key as i32);
                #[cfg(not(any(windows, target_os = "macos")))]
                let reopened = false;
                if reopened && take(id).is_some() {
                    remember();
                    crate::log(&format!("drift: {name} was opened another way; its bubble goes"));
                    let _ = app.emit_to(format!("drift-{id}").as_str(), "ck://drift-burst", ());
                    close_bubble(&app, id, 180);
                    continue;
                }
                // Over everything, now and then (a new always-on-top window can come over it).
                #[cfg(windows)]
                if n % 3 == 0 {
                    if let Some(w) = app.get_webview_window(&format!("drift-{id}")) {
                        if let Ok(h) = w.hwnd() {
                            use windows_sys::Win32::UI::WindowsAndMessaging::{SetWindowPos, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE};
                            unsafe { SetWindowPos(h.0 as _, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE) };
                        }
                    }
                }
            }
        }
    });
}

fn close_bubble(app: &AppHandle, id: u32, after_ms: u64) {
    let a = app.clone();
    spawn!(move || {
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
    spawn!(|| {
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
        .item(&MenuItemBuilder::with_id(format!("drift:there:{id}"), format!("Bring {name} back where it was")).build(&app).unwrap())
        .item(&MenuItemBuilder::with_id(format!("drift:beside:{id}"), "Open it next to the bubble").build(&app).unwrap())
        .item(&PredefinedMenuItem::separator(&app).unwrap())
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
    spawn!(drift_front);
}

#[tauri::command]
pub fn drift_all_back() {
    spawn!(bring_all_back);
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
    spawn!(move || {
        let mut shown_at: Option<(i32, i32)> = None;
        let mut near_since: Option<Instant> = None;
        let mut away_since: Option<Instant> = None;
        let mut lit = false;
        let hide = |shown_at: &mut Option<(i32, i32)>| {
            if shown_at.take().is_some() {
                if let Some(w) = app.get_webview_window("drift-dots") {
                    #[cfg(windows)]
                    crate::coach::hide_quietly(&w);
                    #[cfg(not(windows))]
                    let _ = w.hide();
                }
            }
        };
        loop {
            std::thread::sleep(Duration::from_millis(110));
            let s = settings();
            let want = if s.on && s.dots { dots_spot() } else { None };
            let always = s.button != "hover";
            let pointer = crate::win::pointer();
            // Anywhere on the window's top bar (its title, its tabs).
            let near = match (want, pointer) {
                (Some((_, _, y, k, left, right)), Some((px, py))) => px >= left && px <= right && py >= y - 8.0 * k && py <= y + 34.0 * k,
                _ => false,
            };
            let on_dots = matches!((shown_at, pointer), (Some((x, y)), Some((px, py))) if px >= x as f64 - 6.0 && px <= x as f64 + BTN_W * 2.0 + 6.0 && py >= y as f64 - 6.0 && py <= y as f64 + BTN_H * 2.0);
            // Always: on the window you're in, faded, and lit while you point at its top bar.
            if always {
                match want {
                    Some((key, x, y, k, _, _)) => {
                        let spot = ((x - BTN_W / 2.0 * k).round() as i32, y.round() as i32);
                        if shown_at != Some(spot) && !(on_dots && shown_at.is_some()) {
                            DOTS_ON.store(key, Ordering::SeqCst);
                            show_dots(&app, spot, k);
                            shown_at = Some(spot);
                        }
                    }
                    None if !on_dots => hide(&mut shown_at),
                    None => {}
                }
                let now_lit = near || on_dots;
                if now_lit != lit {
                    lit = now_lit;
                    let _ = app.emit_to("drift-dots", "ck://drift-lit", lit);
                }
                continue;
            }
            if near {
                away_since = None;
                let since = *near_since.get_or_insert_with(Instant::now);
                if since.elapsed() > Duration::from_millis(160) {
                    if let Some((key, x, y, k, _, _)) = want {
                        let spot = ((x - BTN_W / 2.0 * k).round() as i32, y.round() as i32);
                        if shown_at != Some(spot) {
                            DOTS_ON.store(key, Ordering::SeqCst);
                            show_dots(&app, spot, k);
                            shown_at = Some(spot);
                            let _ = app.emit_to("drift-dots", "ck://drift-lit", true);
                        }
                    }
                }
            } else {
                near_since = None;
                if shown_at.is_some() && !on_dots {
                    let since = *away_since.get_or_insert_with(Instant::now);
                    if since.elapsed() > Duration::from_millis(350) {
                        hide(&mut shown_at);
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
fn dots_spot() -> Option<(i64, f64, f64, f64, f64, f64)> {
    #[cfg(windows)]
    {
        let (key, r) = front_rect()?;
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
        Some((key, x, r.1.max(f.y) + 3.0 * k, k, r.0, r.0 + r.2))
    }
    #[cfg(target_os = "macos")]
    {
        let (key, r) = front_rect()?;
        if r.2 < 260.0 {
            return None;
        }
        Some((key, r.0 + r.2 / 2.0, r.1 + 3.0, 1.0, r.0, r.0 + r.2))
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    None
}

fn show_dots(app: &AppHandle, spot: (i32, i32), k: f64) {
    let w = match app.get_webview_window("drift-dots") {
        Some(w) => w,
        None => {
            let b = WebviewWindowBuilder::new(app, "drift-dots", WebviewUrl::App("drift.html?dots=1".into()))
        .additional_browser_args(crate::WEB_ARGS)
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
                // Its shape from here, so it never starts cut to nothing (the page refines it).
                crate::shape::rounded(&w, 0.0, 0.0, BTN_W, BTN_H, 12.0);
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
    {
        let _ = w.set_position(tauri::PhysicalPosition::new(spot.0, spot.1));
        // Never the focus: the window under it stays the one in front.
        crate::coach::show_quietly(&w);
    }
    #[cfg(not(windows))]
    {
        let _ = w.set_position(tauri::LogicalPosition::new(spot.0 as f64, spot.1 as f64));
        let _ = w.show();
    }
}

/// The dots were clicked: drift the window they sit on.
#[tauri::command]
pub fn drift_dots_click(app: AppHandle) {
    if let Some(w) = app.get_webview_window("drift-dots") {
        #[cfg(windows)]
        crate::coach::hide_quietly(&w);
        #[cfg(not(windows))]
        let _ = w.hide();
    }
    let key = DOTS_ON.load(Ordering::SeqCst);
    spawn!(move || drift_window(Some(key)));
}

// ------------------------------------------------------------------ the build's own check (Windows)

/// The window in front, as Drift sees it.
#[cfg(windows)]
pub fn ci_front() -> Option<(i64, (f64, f64, f64, f64))> {
    front_rect()
}

/// Where a window is (what you see of it), if it's showing and not minimised.
#[cfg(windows)]
pub fn ci_rect(key: i64) -> Option<(f64, f64, f64, f64)> {
    rect_of(key)
}

/// The bubbles: id, the window it holds, where the bubble is and its side.
#[cfg(windows)]
pub fn ci_bubbles() -> Vec<(u32, i64, f64, f64, f64)> {
    BUBBLES.lock().unwrap().iter().map(|b| (b.id, b.key, b.x, b.y, b.side)).collect()
}

/// A click on a bubble (where it was, or next to the bubble).
#[cfg(windows)]
pub fn ci_back(id: u32, beside: bool) {
    back_as(id, Some(beside));
}

/// The Drift button: is it showing, and on which window.
#[cfg(windows)]
pub fn ci_button() -> (bool, i64) {
    let shown = app_handle().and_then(|a| a.get_webview_window("drift-dots")).and_then(|w| w.hwnd().ok()).map(|h| unsafe { windows_sys::Win32::UI::WindowsAndMessaging::IsWindowVisible(h.0 as _) != 0 }).unwrap_or(false);
    (shown, DOTS_ON.load(Ordering::SeqCst))
}

/// The Drift button clicked.
#[cfg(windows)]
pub fn ci_button_click() {
    drift_window(Some(DOTS_ON.load(Ordering::SeqCst)));
}

/// A window, as a line: showing, minimised, in front, where.
#[cfg(windows)]
pub fn ci_window(key: i64) -> String {
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, IsIconic, IsWindowVisible};
    let h = key as usize as windows_sys::Win32::Foundation::HWND;
    unsafe {
        format!(
            "showing {}, minimised {}, in front {}, at {:?}",
            IsWindowVisible(h) != 0,
            IsIconic(h) != 0,
            GetForegroundWindow() == h,
            rect_of(key).map(|r| (r.0 as i32, r.1 as i32, r.2 as i32, r.3 as i32))
        )
    }
}

/// A bubble's own window, as a line: showing, its shape (Windows' region), on top of everything.
#[cfg(windows)]
pub fn ci_bubble(label: &str) -> String {
    use windows_sys::Win32::Graphics::Gdi::{CreateRectRgn, DeleteObject, GetWindowRgn};
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetWindowLongPtrW, IsWindowVisible, GWL_EXSTYLE, WS_EX_TOPMOST};
    let Some(w) = app_handle().and_then(|a| a.get_webview_window(label)) else { return "no window".into() };
    let Ok(h) = w.hwnd() else { return "no handle".into() };
    unsafe {
        let h = h.0 as windows_sys::Win32::Foundation::HWND;
        let rgn = CreateRectRgn(0, 0, 0, 0);
        // 0 none set (the whole window), 1 empty, 2 one box, 3 a shape.
        let kind = GetWindowRgn(h, rgn);
        DeleteObject(rgn as _);
        let shape = match kind {
            1 => "cut to nothing",
            2 | 3 => "shaped",
            _ => "whole window",
        };
        format!("showing {}, {shape}, on top {}", IsWindowVisible(h) != 0, GetWindowLongPtrW(h, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST != 0)
    }
}
