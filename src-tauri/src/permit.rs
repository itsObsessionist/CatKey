//! A small window that says when the system keeps something from Cat Key (the microphone),
//! with a button straight to the settings page where it's let in.

use crate::shape::SeeThrough;
use tauri::{AppHandle, Manager, PhysicalPosition, WebviewUrl, WebviewWindowBuilder};

const LABEL: &str = "permit";

/// Ask for `kind` ("mic"). From any thread: the window is made on one of its own.
pub fn show(app: &AppHandle, kind: &'static str) {
    let app = app.clone();
    spawn!(move || {
        if let Some(w) = app.get_webview_window(LABEL) {
            let _ = w.eval(&format!("window.__permit && window.__permit('{kind}')"));
            place(&app, &w);
            let _ = w.show();
            let _ = w.set_focus();
            return;
        }
        let b = WebviewWindowBuilder::new(&app, LABEL, WebviewUrl::App(format!("permit.html?k={kind}").into()))
        .additional_browser_args(crate::WEB_ARGS)
            .title("Cat Key")
            .inner_size(460.0, 280.0)
            .decorations(false)
            .see_through()
            .shadow(false)
            .always_on_top(true)
            .skip_taskbar(true)
            .resizable(false)
            .focused(true)
            .visible(false);
        #[cfg(windows)]
        let b = b.disable_drag_drop_handler();
        #[cfg(target_os = "macos")]
        let b = b.accept_first_mouse(true);
        let w = match b.build() {
            Ok(w) => w,
            Err(e) => {
                crate::log(&format!("permit window: {e}"));
                return;
            }
        };
        #[cfg(target_os = "macos")]
        let _ = w.set_visible_on_all_workspaces(true);
        place(&app, &w);
        // The page shows itself once it has drawn (no white flash).
    });
}

/// Under the top edge of the screen with the pointer, in the middle (below the island).
fn place(app: &AppHandle, w: &tauri::WebviewWindow) {
    let mon = app
        .cursor_position()
        .ok()
        .and_then(|p| app.monitor_from_point(p.x, p.y).ok().flatten())
        .or_else(|| app.primary_monitor().ok().flatten());
    let (Some(m), Ok(size)) = (mon, w.outer_size()) else { return };
    let (mp, ms) = (m.position(), m.size());
    let x = mp.x + (ms.width as i32 - size.width as i32) / 2;
    let y = mp.y + (110.0 * m.scale_factor()).round() as i32;
    let _ = w.set_position(PhysicalPosition::new(x, y));
}

/// The page is drawn: show it.
#[tauri::command]
pub fn permit_ready(app: AppHandle) {
    if let Some(w) = app.get_webview_window(LABEL) {
        let _ = w.show();
        let _ = w.set_focus();
    }
}

/// Done with it (a button, or Esc): close it, so it costs nothing while it isn't needed.
#[tauri::command(async)]
pub fn permit_close(app: AppHandle) {
    if let Some(w) = app.get_webview_window(LABEL) {
        let _ = w.close();
    }
}

// ------------------------------------------------------------------ the drag-in guide (Mac)

const GUIDE: &str = "guide";

/// Beside System Settings, open at a list apps are added to (Accessibility…): a small card
/// with Cat Key's icon to drag into the list, and the + way, for when Cat Key isn't there.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn guide(app: &AppHandle, list: &'static str) {
    let app = app.clone();
    spawn!(move || {
        if let Some(w) = app.get_webview_window(GUIDE) {
            let _ = w.close();
            std::thread::sleep(std::time::Duration::from_millis(250));
        }
        let url = format!("guide.html?l={}", list.replace(' ', "%20").replace('&', "%26"));
        let b = WebviewWindowBuilder::new(&app, GUIDE, WebviewUrl::App(url.into()))
        .additional_browser_args(crate::WEB_ARGS)
            .title("Cat Key")
            .inner_size(440.0, 284.0)
            .decorations(false)
            .see_through()
            .shadow(false)
            .always_on_top(true)
            .skip_taskbar(true)
            .resizable(false)
            .focused(false)
            .visible(false);
        #[cfg(target_os = "macos")]
        let b = b.accept_first_mouse(true);
        let Ok(w) = b.build().map_err(|e| crate::log(&format!("guide window: {e}"))) else { return };
        // Bottom middle of the main screen, over System Settings' lower edge.
        if let Ok(Some(m)) = w.primary_monitor() {
            let (mp, ms, k) = (m.position(), m.size(), m.scale_factor());
            let (gw, gh) = ((440.0 * k) as i32, (228.0 * k) as i32);
            let _ = w.set_position(PhysicalPosition::new(mp.x + (ms.width as i32 - gw) / 2, mp.y + ms.height as i32 - gh - (120.0 * k) as i32));
        }
        // Over System Settings (which comes to the front as it opens).
        #[cfg(target_os = "macos")]
        crate::mac_win::set_layer(&w, crate::mac_win::level::OVER_MENU_BAR, crate::mac_win::behavior::EVERYWHERE);
        // It closes by itself after a while.
        let w2 = w.clone();
        spawn!(move || {
            std::thread::sleep(std::time::Duration::from_secs(180));
            let _ = w2.close();
        });
    });
}

/// The guide's page is drawn: show it without taking the keyboard from System Settings.
#[tauri::command]
pub fn guide_ready(app: AppHandle) {
    if let Some(w) = app.get_webview_window(GUIDE) {
        #[cfg(target_os = "macos")]
        crate::mac_win::show_quietly(&w);
        #[cfg(not(target_os = "macos"))]
        let _ = w.show();
    }
}

#[tauri::command(async)]
pub fn guide_close(app: AppHandle) {
    if let Some(w) = app.get_webview_window(GUIDE) {
        let _ = w.close();
    }
}

/// Cat Key itself (its app), dragged out of the guide: dropped into the list in System
/// Settings, macOS adds it there.
#[tauri::command]
pub fn guide_drag(app: AppHandle, window: tauri::WebviewWindow) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let bundle = exe.ancestors().nth(3).map(|p| p.to_path_buf()).ok_or("not inside an app")?;
    if bundle.extension().and_then(|e| e.to_str()) != Some("app") {
        return Err("Cat Key isn't running from its app.".into());
    }
    let w = window.clone();
    app.run_on_main_thread(move || {
        let image = drag::Image::Raw(include_bytes!("../icons/128x128.png").to_vec());
        #[cfg(target_os = "linux")]
        let Ok(w) = w.gtk_window() else { return };
        let _ = drag::start_drag(&w, drag::DragItem::Files(vec![bundle]), image, |_, _| {}, drag::Options { skip_animatation_on_cancel_or_failure: false, mode: drag::DragMode::Copy });
    })
    .map_err(|e| e.to_string())
}
