//! Desktop widgets: the date and time in big letters, a calendar, how hard the computer
//! works, the focus timer and a to-do list, sitting on the desktop like stickers.
//!
//! One see-through window over the main screen's desktop, clipped to the widgets, so the
//! icons and everything around them still take clicks. It belongs to the desktop itself (the
//! desktop window is its owner), so it always sits right on top of the desktop and under
//! every app, whether it's locked or not, and it comes up with the desktop when you show the
//! desktop. Only while you type a to-do does it take the keyboard.
//!
//! On a Mac the window sits just over the desktop icons and under every app, on every Space,
//! and lets the pointer through wherever there's no widget.

use crate::shape::SeeThrough;
use catkey_core::config::WidgetSettings;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

static APP: Mutex<Option<AppHandle>> = Mutex::new(None);
static NOW: Mutex<Option<WidgetSettings>> = Mutex::new(None);
static WATCHING: AtomicBool = AtomicBool::new(false);
/// A to-do is being typed: the window may stay in front and take the keyboard.
static TYPING: AtomicBool = AtomicBool::new(false);

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct Todo {
    pub id: String,
    pub text: String,
    #[serde(default)]
    pub done: bool,
}

fn app_handle() -> Option<AppHandle> {
    APP.lock().ok()?.clone()
}

pub fn settings() -> WidgetSettings {
    NOW.lock().ok().and_then(|n| n.clone()).unwrap_or_default()
}

/// The computer widget is showing: the vitals are worth reading.
pub fn wants_vitals() -> bool {
    let s = settings();
    s.on && s.items.iter().any(|i| i.kind == "computer" && i.on)
}

pub fn start(app: &AppHandle, s: &WidgetSettings) {
    *APP.lock().unwrap() = Some(app.clone());
    set_settings(s);
}

pub fn set_settings(s: &WidgetSettings) {
    let before = NOW.lock().unwrap().replace(s.clone());
    let Some(app) = app_handle() else { return };
    if !cfg!(any(windows, target_os = "macos")) {
        return;
    }
    let _ = app.emit_to("widgets", "ck://widgets-settings", s);
    let any = s.on && s.items.iter().any(|i| i.on);
    let was = before.map(|b| b.on && b.items.iter().any(|i| i.on)).unwrap_or(false);
    // Already on the desktop: the page takes the new settings by itself. Placing and showing it
    // again (on every saved setting, a new cat say) made it flash in front of your windows.
    let showing = app.get_webview_window("widgets").map(|w| w.is_visible().unwrap_or(false)).unwrap_or(false);
    if any && was && showing {
        watch();
        return;
    }
    if any {
        let app2 = app.clone();
        spawn!(move || {
            let w = match app2.get_webview_window("widgets") {
                Some(w) => w,
                None => match build(&app2) {
                    Some(w) => w,
                    None => return,
                },
            };
            place(&w);
            #[cfg(windows)]
            {
                own_by_desktop(&w);
                crate::coach::show_quietly(&w);
                to_back(&w);
            }
            #[cfg(target_os = "macos")]
            {
                crate::mac_win::show_quietly(&w);
                std::thread::sleep(Duration::from_millis(250));
                crate::shape::moved(&w);
            }
        });
        watch();
    } else if let Some(w) = app.get_webview_window("widgets") {
        crate::shape::hide(&w);
    }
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
    let b = WebviewWindowBuilder::new(app, "widgets", WebviewUrl::App("widgets.html".into()))
        .additional_browser_args(crate::WEB_ARGS)
        .title("Cat Key widgets")
        .inner_size(1200.0, 800.0)
        .decorations(false)
        .see_through()
        .shadow(false)
        .always_on_top(false)
        .skip_taskbar(true)
        .resizable(false)
        .focused(false)
        .visible(false);
    #[cfg(target_os = "macos")]
    let b = b.accept_first_mouse(true);
    let w = b.build().map_err(|e| crate::log(&format!("widgets window: {e}"))).ok()?;
    #[cfg(windows)]
    {
        crate::dock_drop::tool_window(&w);
        set_no_activate(&w, true);
    }
    // Just over the desktop icons, under every app, on every Space.
    #[cfg(target_os = "macos")]
    {
        crate::mac_win::set_layer(&w, crate::mac_win::level::over_icons(), crate::mac_win::behavior::DESKTOP);
        // Clicks go through until the pointer is over what it draws (see shape.rs).
        let _ = w.set_ignore_cursor_events(true);
    }
    std::thread::sleep(Duration::from_millis(300));
    crate::log("widgets: window ready");
    Some(w)
}

/// Over the main screen's work area (above the taskbar).
fn place(w: &WebviewWindow) {
    let Some(m) = w.primary_monitor().ok().flatten() else { return };
    #[cfg_attr(not(any(windows, target_os = "macos")), allow(unused_mut))]
    let (mut x, mut y, mut ww, mut hh) = (m.position().x, m.position().y, m.size().width as i32, m.size().height as i32);
    // A Mac: the screen without the menu bar (and Apple's Dock, while it shows).
    #[cfg(target_os = "macos")]
    if let Some((vx, vy, vw, vh)) = crate::mac_win::visible_area() {
        let k = m.scale_factor();
        (x, y, ww, hh) = ((vx * k).round() as i32, (vy * k).round() as i32, (vw * k).round() as i32, (vh * k).round() as i32);
    }
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::Foundation::POINT;
        use windows_sys::Win32::Graphics::Gdi::{GetMonitorInfoW, MonitorFromPoint, MONITORINFO, MONITOR_DEFAULTTOPRIMARY};
        let mon = MonitorFromPoint(POINT { x: x + 1, y: y + 1 }, MONITOR_DEFAULTTOPRIMARY);
        let mut mi: MONITORINFO = std::mem::zeroed();
        mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(mon, &mut mi) != 0 {
            x = mi.rcWork.left;
            y = mi.rcWork.top;
            ww = mi.rcWork.right - mi.rcWork.left;
            hh = mi.rcWork.bottom - mi.rcWork.top;
        }
    }
    let _ = w.set_size(PhysicalSize::new(ww.max(200) as u32, hh.max(200) as u32));
    let _ = w.set_position(PhysicalPosition::new(x, y));
}

#[cfg(windows)]
fn hwnd_of(w: &WebviewWindow) -> Option<windows_sys::Win32::Foundation::HWND> {
    w.hwnd().ok().map(|h| h.0 as windows_sys::Win32::Foundation::HWND)
}

#[cfg(windows)]
fn set_no_activate(w: &WebviewWindow, on: bool) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetWindowLongPtrW, SetWindowLongPtrW, GWL_EXSTYLE, WS_EX_NOACTIVATE};
    if let Some(h) = hwnd_of(w) {
        unsafe {
            let ex = GetWindowLongPtrW(h, GWL_EXSTYLE);
            let next = if on { ex | WS_EX_NOACTIVATE as isize } else { ex & !(WS_EX_NOACTIVATE as isize) };
            SetWindowLongPtrW(h, GWL_EXSTYLE, next);
        }
    }
}

/// To the back, right over the desktop and under every app.
#[cfg(windows)]
fn to_back(w: &WebviewWindow) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{SetWindowPos, HWND_BOTTOM, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE};
    if let Some(h) = hwnd_of(w) {
        unsafe { SetWindowPos(h, HWND_BOTTOM, 0, 0, 0, 0, SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE) };
    }
}

/// The desktop window that holds the icons (Progman, or the WorkerW it moved them into).
#[cfg(windows)]
unsafe fn desktop_window() -> windows_sys::Win32::Foundation::HWND {
    use windows_sys::Win32::Foundation::{HWND, LPARAM};
    use windows_sys::Win32::UI::WindowsAndMessaging::{EnumWindows, FindWindowExW, FindWindowW};
    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }
    let progman = FindWindowW(wide("Progman").as_ptr(), std::ptr::null());
    let defview = wide("SHELLDLL_DefView");
    if !progman.is_null() && !FindWindowExW(progman, std::ptr::null_mut(), defview.as_ptr(), std::ptr::null()).is_null() {
        return progman;
    }
    unsafe extern "system" fn holder(top: HWND, lp: LPARAM) -> windows_sys::core::BOOL {
        let defview: Vec<u16> = "SHELLDLL_DefView".encode_utf16().chain(std::iter::once(0)).collect();
        if !FindWindowExW(top, std::ptr::null_mut(), defview.as_ptr(), std::ptr::null()).is_null() {
            *(lp as *mut HWND) = top;
            return 0;
        }
        1
    }
    let mut found: HWND = std::ptr::null_mut();
    EnumWindows(Some(holder), &mut found as *mut HWND as LPARAM);
    if found.is_null() {
        progman
    } else {
        found
    }
}

/// Make the desktop the widgets' owner, so Windows keeps them right over it: under every app,
/// and up with it when the desktop is shown. Again after Explorer restarts. Returns whether it
/// changed.
#[cfg(windows)]
fn own_by_desktop(w: &WebviewWindow) -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetWindow, SetWindowLongPtrW, GWLP_HWNDPARENT, GW_OWNER};
    let Some(h) = hwnd_of(w) else { return false };
    unsafe {
        let desk = desktop_window();
        if desk.is_null() || GetWindow(h, GW_OWNER) == desk {
            return false;
        }
        SetWindowLongPtrW(h, GWLP_HWNDPARENT, desk as isize);
        crate::log("widgets: on the desktop (it owns them now)");
        true
    }
}


/// Keeps the widgets on the desktop: owned by it, and never above an app (locked or not).
/// They're never brought to the front, so no app can end up under them.
fn watch() {
    if WATCHING.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::Builder::new()
        .name("catkey-widgets".into())
        .spawn(|| {
            let mut missing = 0u32;
            loop {
            std::thread::sleep(Duration::from_millis(700));
            let s = settings();
            if !s.on || TYPING.load(Ordering::SeqCst) {
                continue;
            }
            let Some(w) = app_handle().and_then(|a| a.get_webview_window("widgets")) else {
                // Explorer restarting takes windows it owns with it: make them again.
                missing += 1;
                if missing == 4 && s.items.iter().any(|i| i.on) {
                    crate::log("widgets: their window was gone; making it again");
                    set_settings(&s);
                }
                continue;
            };
            missing = 0;
            #[cfg(windows)]
            {
                own_by_desktop(&w);
                to_back(&w);
            }
            // A Mac: the free part of the screen changed (Apple's Dock hid, or a new screen):
            // the widgets' window follows it.
            #[cfg(target_os = "macos")]
            {
                static AREA: Mutex<Option<(f64, f64, f64, f64)>> = Mutex::new(None);
                static TICK: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
                if TICK.fetch_add(1, Ordering::Relaxed) % 4 == 3 {
                    let now = crate::mac_win::visible_area();
                    let before = std::mem::replace(&mut *AREA.lock().unwrap_or_else(|e| e.into_inner()), now);
                    if before.is_some() && now.is_some() && before != now {
                        place(&w);
                        std::thread::sleep(Duration::from_millis(200));
                        crate::shape::moved(&w);
                    }
                }
            }
            #[cfg(not(any(windows, target_os = "macos")))]
            let _ = w;
            }
        })
        .ok();
}

fn todo_file() -> PathBuf {
    crate::app::config_dir().join("todo.json")
}

// ------------------------------------------------------------------ commands

#[tauri::command]
pub fn widgets_info() -> WidgetSettings {
    settings()
}

/// Your to-do list.
#[tauri::command]
pub fn widgets_todos() -> Vec<Todo> {
    std::fs::read_to_string(todo_file()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

/// Save the to-do list (the widget sends all of it).
#[tauri::command]
pub fn widgets_todos_save(app: AppHandle, todos: Vec<Todo>) -> Result<(), String> {
    let list: Vec<Todo> = todos.into_iter().filter(|t| !t.text.trim().is_empty()).take(200).collect();
    let json = serde_json::to_string_pretty(&list).map_err(|e| e.to_string())?;
    std::fs::write(todo_file(), json).map_err(|e| format!("Couldn't save the to-do list: {e}"))?;
    let _ = app.emit("ck://todos", &list);
    Ok(())
}

/// Typing a to-do: the widgets come forward and take the keyboard; done, they go back.
#[tauri::command]
pub fn widgets_typing(app: AppHandle, on: bool) {
    TYPING.store(on, Ordering::SeqCst);
    let Some(w) = app.get_webview_window("widgets") else { return };
    #[cfg(windows)]
    {
        set_no_activate(&w, !on);
        if on {
            let _ = w.set_focus();
        } else {
            to_back(&w);
        }
    }
    #[cfg(target_os = "macos")]
    if on {
        let _ = w.set_focus();
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    let _ = (w, on);
}

/// A widget was dragged somewhere: remember where (as a fraction of the screen).
#[tauri::command]
pub fn widgets_move(app: AppHandle, kind: String, x: f64, y: f64) {
    let state = app.state::<crate::app::AppState>();
    let mut cfg = state.config.lock().unwrap().clone();
    if let Some(i) = cfg.settings.widgets.items.iter_mut().find(|i| i.kind == kind) {
        i.x = x.clamp(0.0, 0.98);
        i.y = y.clamp(0.0, 0.98);
    } else {
        return;
    }
    if let Ok(cfg) = crate::app::apply_config(&app, cfg) {
        let _ = app.emit_to("main", "ck://settings", &cfg.settings);
    }
}

/// Where the pointer is, in the widgets window's own (CSS) pixels: the cat clock's eyes
/// follow it. None while it can't be told.
#[tauri::command]
pub fn widgets_cursor(app: AppHandle) -> Option<(f64, f64)> {
    // On a Mac: from where the window was last measured (asking the window itself waits for
    // the main thread, and this is asked several times a second).
    #[cfg(target_os = "macos")]
    if let (Some((fx, fy, _, _)), Some((px, py))) = (crate::shape::frame_of("widgets"), crate::mac_switch::pointer()) {
        return Some((px - fx, py - fy));
    }
    let w = app.get_webview_window("widgets")?;
    let k = w.scale_factor().ok()?;
    let at = w.inner_position().ok()?;
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::Foundation::POINT;
        use windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos;
        let mut p = POINT { x: 0, y: 0 };
        if GetCursorPos(&mut p) == 0 {
            return None;
        }
        Some(((p.x - at.x) as f64 / k, (p.y - at.y) as f64 / k))
    }
    #[cfg(target_os = "macos")]
    {
        let (px, py) = crate::mac_switch::pointer()?;
        Some((px - at.x as f64 / k, py - at.y as f64 / k))
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = (k, at);
        None
    }
}

/// The widgets' settings button: Cat Key on the Widgets page.
#[tauri::command]
pub fn widgets_open_settings(app: AppHandle) {
    crate::app::show_main(&app);
    let _ = app.emit_to("main", "ck://goto", "widgets");
}

/// Copy a to-do's words (the side peek's Copy button).
#[tauri::command]
pub fn widgets_copy(text: String) -> bool {
    crate::win::clipboard_write_text(&text)
}
