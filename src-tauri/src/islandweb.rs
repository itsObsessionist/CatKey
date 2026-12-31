//! The Cat Island's web: a small browser that drops down from the island like a phone held
//! up in front of you. Its body (address bar, back, forward, reload, close) is one of Cat
//! Key's own pages; the website shows in a second window set into it, which has no way to
//! reach Cat Key itself. Sites get the phone layout. Links that want a new window open in
//! the same one; anything that isn't a web page (mail links, apps) goes to Windows.

use serde::Serialize;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

/// The phone (CSS pixels) and where the page sits inside it.
const W: f64 = 410.0;
const H: f64 = 824.0;
const TOP: f64 = 88.0;
const BOTTOM: f64 = 62.0;
const SIDE: f64 = 12.0;
const MOBILE_UA: &str = "Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Mobile Safari/537.36";
const HOME: &str = "https://www.google.com/";

static LAST: Mutex<Option<String>> = Mutex::new(None);

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct PageInfo {
    pub url: String,
    pub loading: bool,
    pub title: String,
}

fn rects(app: &AppHandle) -> Option<((i32, i32, u32, u32), (i32, i32, u32, u32))> {
    let m = app.primary_monitor().ok().flatten()?;
    let k = m.scale_factor();
    let (mx, my, mw) = (m.position().x as f64, m.position().y as f64, m.size().width as f64);
    let (w, h) = (W * k, H * k);
    let x = mx + (mw - w) / 2.0;
    let y = my + 46.0 * k;
    let frame = (x.round() as i32, y.round() as i32, w.round() as u32, h.round() as u32);
    let page = ((x + SIDE * k).round() as i32, (y + TOP * k).round() as i32, (w - 2.0 * SIDE * k).round() as u32, (h - (TOP + BOTTOM) * k).round() as u32);
    Some((frame, page))
}

fn put(w: &WebviewWindow, r: (i32, i32, u32, u32)) {
    let _ = w.set_size(PhysicalSize::new(r.2, r.3));
    let _ = w.set_position(PhysicalPosition::new(r.0, r.1));
}

fn emit(app: &AppHandle, url: &str, loading: bool, title: &str) {
    let _ = app.emit_to("islandweb", "ck://islandweb", PageInfo { url: url.into(), loading, title: title.into() });
}

/// Round the page's corners (Windows 11), so it sits in the phone's screen.
#[cfg(windows)]
fn round(w: &WebviewWindow) {
    use windows_sys::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND};
    if let Ok(h) = w.hwnd() {
        let pref = DWMWCP_ROUND;
        unsafe {
            DwmSetWindowAttribute(h.0 as _, DWMWA_WINDOW_CORNER_PREFERENCE as u32, &pref as *const _ as *const _, std::mem::size_of_val(&pref) as u32);
        }
    }
}

fn build_page(app: &AppHandle, url: &str) -> Option<WebviewWindow> {
    let target: tauri::Url = url.parse().ok()?;
    let app2 = app.clone();
    let app3 = app.clone();
    let app4 = app.clone();
    let b = WebviewWindowBuilder::new(app, "islandpage", WebviewUrl::External(target))
        .additional_browser_args(crate::WEB_ARGS)
        .title("Cat Island web")
        .decorations(false)
        .shadow(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .visible(false)
        .focused(true)
        .user_agent(MOBILE_UA)
        .on_navigation(move |u| {
            if matches!(u.scheme(), "http" | "https" | "about" | "data" | "blob") {
                return true;
            }
            // mailto:, tel:, an app's own link: Windows handles those.
            #[cfg(windows)]
            let _ = crate::win::open_url(u.as_str());
            let _ = &app2;
            false
        })
        .on_new_window(move |u, _features| {
            // A link that wants a new window: open it right here instead.
            let app = app3.clone();
            spawn!(move || {
                if let Some(w) = app.get_webview_window("islandpage") {
                    let _ = w.navigate(u);
                }
            });
            tauri::webview::NewWindowResponse::Deny
        })
        .on_page_load(move |w, p| {
            let loading = matches!(p.event(), tauri::webview::PageLoadEvent::Started);
            let url = p.url().to_string();
            *LAST.lock().unwrap() = Some(url.clone());
            let title = w.title().unwrap_or_default();
            emit(&app4, &url, loading, &title);
        })
        .on_document_title_changed(|w, title| {
            let url = w.url().map(|u| u.to_string()).unwrap_or_default();
            emit(w.app_handle(), &url, false, &title);
        });
    #[cfg(windows)]
    let b = b.disable_drag_drop_handler();
    let w = b.build().map_err(|e| crate::log(&format!("island web page: {e}"))).ok()?;
    #[cfg(windows)]
    {
        crate::dock_drop::tool_window(&w);
        round(&w);
    }
    Some(w)
}

fn build_frame(app: &AppHandle) -> Option<WebviewWindow> {
    let b = WebviewWindowBuilder::new(app, "islandweb", WebviewUrl::App("islandweb.html".into()))
        .additional_browser_args(crate::WEB_ARGS)
        .title("Cat Island web")
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .visible(false)
        .focused(false);
    let w = b.build().map_err(|e| crate::log(&format!("island web frame: {e}"))).ok()?;
    #[cfg(windows)]
    crate::dock_drop::tool_window(&w);
    std::thread::sleep(std::time::Duration::from_millis(250));
    Some(w)
}

/// Open the phone (at `url`, or where it was, or the start page).
pub fn open(app: &AppHandle, url: Option<String>) {
    let Some((fr, pr)) = rects(app) else { return };
    let frame = match app.get_webview_window("islandweb") {
        Some(w) => w,
        None => match build_frame(app) {
            Some(w) => w,
            None => return,
        },
    };
    put(&frame, fr);
    let _ = frame.show();
    let _ = app.emit_to("islandweb", "ck://islandweb-open", ());
    let start = url.clone().or_else(|| LAST.lock().ok().and_then(|g| g.clone())).unwrap_or_else(|| HOME.into());
    let page = match app.get_webview_window("islandpage") {
        Some(w) => {
            if let Some(u) = url.and_then(|u| u.parse::<tauri::Url>().ok()) {
                let _ = w.navigate(u);
            }
            w
        }
        None => match build_page(app, &start) {
            Some(w) => w,
            None => return,
        },
    };
    put(&page, pr);
    // Let the phone's body slide in first, then the page.
    std::thread::sleep(std::time::Duration::from_millis(180));
    let _ = page.show();
    let _ = page.set_focus();
    emit(app, &start, false, "");
}

pub fn close(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("islandpage") {
        let _ = w.hide();
    }
    if let Some(w) = app.get_webview_window("islandweb") {
        let _ = w.hide();
    }
}

/// What was typed: a web address, or words to look up.
fn to_url(text: &str) -> String {
    let t = text.trim();
    if t.starts_with("http://") || t.starts_with("https://") {
        return t.into();
    }
    if !t.contains(' ') && t.contains('.') && !t.ends_with('.') {
        return format!("https://{t}");
    }
    let q: String = t.bytes().map(|b| match b {
        b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
        b' ' => "+".into(),
        _ => format!("%{b:02X}"),
    }).collect();
    format!("https://www.google.com/search?q={q}")
}

// ------------------------------------------------------------------ commands

#[tauri::command]
pub fn islandweb_open(app: AppHandle, url: Option<String>) {
    let url = url.filter(|u| !u.trim().is_empty()).map(|u| to_url(&u));
    spawn!(move || open(&app, url));
}

#[tauri::command]
pub fn islandweb_close(app: AppHandle) {
    close(&app);
}

#[tauri::command]
pub fn islandweb_go(app: AppHandle, text: String) {
    let url = to_url(&text);
    if let (Some(w), Ok(u)) = (app.get_webview_window("islandpage"), url.parse::<tauri::Url>()) {
        let _ = w.navigate(u);
        let _ = w.set_focus();
    }
}

/// "back", "forward", "reload", "home" or "browser" (open this page in your browser).
#[tauri::command]
pub fn islandweb_nav(app: AppHandle, what: String) -> Result<(), String> {
    let Some(w) = app.get_webview_window("islandpage") else { return Ok(()) };
    match what.as_str() {
        "back" => w.eval("history.back()").map_err(|e| e.to_string()),
        "forward" => w.eval("history.forward()").map_err(|e| e.to_string()),
        "reload" => w.eval("location.reload()").map_err(|e| e.to_string()),
        "home" => w.navigate(HOME.parse().map_err(|_| "bad url")?).map_err(|e| e.to_string()),
        "browser" => {
            let url = w.url().map_err(|e| e.to_string())?.to_string();
            close(&app);
            #[cfg(any(windows, target_os = "linux"))]
            return crate::win::open_url(&url);
            #[cfg(target_os = "macos")]
            return std::process::Command::new("open").arg(&url).spawn().map(|_| ()).map_err(|e| e.to_string());
        }
        _ => Ok(()),
    }
}
