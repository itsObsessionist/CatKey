//! Live wallpapers: a window that sits behind the desktop icons, in the layer where Windows
//! draws the wallpaper, and plays either one of Cat Key's own scenes (coded in 3D, with our
//! cats) or a video or picture of your own (an MP4 from Lively's gallery, say).
//!
//! It pauses while a window is maximized or a game fills the screen, so it never takes the
//! graphics card from you, and the normal wallpaper comes back the moment it's turned off.
//! Your videos are copied into Cat Key's folder (wallpapers/) and played from there by a
//! little `ckwall://` address that serves only that folder.
//!
//! On a Mac the window sits at the desktop picture's own level, under the icons, on every
//! Space, and lets every click through to the desktop.

use catkey_core::config::WallpaperSettings;
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

static APP: Mutex<Option<AppHandle>> = Mutex::new(None);
static NOW: Mutex<Option<WallpaperSettings>> = Mutex::new(None);
static WATCHING: AtomicBool = AtomicBool::new(false);
static PAUSED: AtomicBool = AtomicBool::new(false);
/// The window is being made: settings that arrive meanwhile use the window this makes.
static BUILDING: AtomicBool = AtomicBool::new(false);
/// What the wallpaper is doing, for its settings page: "off", "starting", "showing",
/// "covered" (another app's wallpaper sits over ours) or "no-layer" (no desktop layer found).
static STATUS: Mutex<(&'static str, String)> = Mutex::new(("off", String::new()));

fn set_status(state: &'static str, by: String) {
    if let Ok(mut s) = STATUS.lock() {
        *s = (state, by);
    }
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct WallStatus {
    pub state: String,
    /// The app whose wallpaper covers ours, when there is one ("Lively Wallpaper").
    pub by: String,
}

/// How the wallpaper is doing, shown on its settings page.
#[tauri::command]
pub fn wallpaper_status() -> WallStatus {
    let (state, by) = STATUS.lock().map(|s| (s.0.to_string(), s.1.clone())).unwrap_or_default();
    WallStatus { state, by }
}

/// Files a wallpaper can be.
const KINDS: [&str; 7] = ["mp4", "webm", "mov", "jpg", "jpeg", "png", "gif"];
const MAX_BYTES: u64 = 600 * 1024 * 1024;

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct WallFile {
    pub name: String,
    pub bytes: u64,
    pub video: bool,
}

fn app_handle() -> Option<AppHandle> {
    APP.lock().ok()?.clone()
}

pub fn settings() -> WallpaperSettings {
    NOW.lock().ok().and_then(|n| n.clone()).unwrap_or_default()
}

pub fn dir() -> PathBuf {
    let d = crate::app::config_dir().join("wallpapers");
    let _ = std::fs::create_dir_all(&d);
    d
}

pub fn start(app: &AppHandle, s: &WallpaperSettings) {
    *APP.lock().unwrap() = Some(app.clone());
    set_settings(s);
}

pub fn set_settings(s: &WallpaperSettings) {
    let before = NOW.lock().unwrap().replace(s.clone());
    let Some(app) = app_handle() else { return };
    if !cfg!(any(windows, target_os = "macos")) {
        return;
    }
    let _ = app.emit_to("wallpaper", "ck://wallpaper", s);
    if s.on {
        let app2 = app.clone();
        spawn!(move || {
            if app2.get_webview_window("wallpaper").is_none() && !BUILDING.load(Ordering::SeqCst) {
                set_status("starting", String::new());
                if let Some(w) = build(&app2) {
                    #[cfg(windows)]
                    unsafe {
                        win::attach(&w)
                    };
                    #[cfg(target_os = "macos")]
                    mac_attach(&w);
                    #[cfg(not(any(windows, target_os = "macos")))]
                    let _ = w;
                } else {
                    set_status("no-layer", String::new());
                }
            }
        });
        // A new choice: try again even if another wallpaper app won before.
        GAVE_UP.store(false, Ordering::SeqCst);
        watch();
    } else if before.map(|b| b.on).unwrap_or(false) {
        set_status("off", String::new());
        if let Some(w) = app.get_webview_window("wallpaper") {
            let _ = w.destroy();
        }
        #[cfg(windows)]
        unsafe {
            win::repaint_desktop()
        };
    }
}

/// When Cat Key quits: give the desktop its own wallpaper back.
pub fn stop() {
    if let Some(w) = app_handle().and_then(|a| a.get_webview_window("wallpaper")) {
        let _ = w.destroy();
        #[cfg(windows)]
        unsafe {
            win::repaint_desktop()
        };
    }
}

fn build(app: &AppHandle) -> Option<WebviewWindow> {
    if BUILDING.swap(true, Ordering::SeqCst) {
        return None;
    }
    let made = build_now(app);
    BUILDING.store(false, Ordering::SeqCst);
    made
}

/// The window is being made: settings that arrive meanwhile use the window this makes.

fn build_now(app: &AppHandle) -> Option<WebviewWindow> {
    let b = WebviewWindowBuilder::new(app, "wallpaper", WebviewUrl::App("wallpaper.html".into()))
        .additional_browser_args(crate::WEB_ARGS)
        .title("Cat Key wallpaper")
        .inner_size(1280.0, 720.0)
        .decorations(false)
        .shadow(false)
        .skip_taskbar(true)
        .resizable(false)
        .focused(false)
        .visible(false);
    let w = b.build().map_err(|e| crate::log(&format!("wallpaper window: {e}"))).ok()?;
    std::thread::sleep(Duration::from_millis(250));
    crate::log("wallpaper: window ready");
    Some(w)
}

/// A Mac: the whole main screen, at the desktop picture's level (under the icons), on every
/// Space, never taking a click.
#[cfg(target_os = "macos")]
fn mac_attach(w: &WebviewWindow) {
    use crate::mac_win::{behavior, level};
    crate::mac_win::set_layer(w, level::desktop(), behavior::DESKTOP);
    let _ = w.set_ignore_cursor_events(true);
    if let Some(n) = crate::mac_win::notch() {
        crate::mac_win::set_frame(w, 0.0, 0.0, n.screen_w, n.screen_h);
        crate::log(&format!("wallpaper: on the desktop, {}x{} points, under the icons", n.screen_w, n.screen_h));
    }
    crate::mac_win::show_quietly(w);
    set_status("showing", String::new());
}

/// Set when another wallpaper app kept covering ours: stop fighting it until the
/// wallpaper settings change.
static GAVE_UP: AtomicBool = AtomicBool::new(false);

/// Pause while a window is maximized on the main screen or a game fills it. And every couple
/// of seconds, check that the wallpaper is still where it should be: inside the desktop, right
/// under the icons, with nothing else over it. Explorer restarting, or another wallpaper app
/// (Lively, Wallpaper Engine) putting its own window there, can move it or cover it; then it
/// goes back, and if the other app keeps covering it, the settings page says which app.
fn watch() {
    if WATCHING.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::Builder::new()
        .name("catkey-wallpaper".into())
        .spawn(|| {
            let mut tick = 0u32;
            #[cfg(windows)]
            let mut fixes: Vec<std::time::Instant> = Vec::new();
            #[cfg(windows)]
            let mut last_reason = String::new();
            // After it keeps falling out with no app to blame (Explorer starting over, say),
            // wait longer and longer before the next try instead of re-hanging it every two
            // seconds: each try nudges Explorer, and doing that forever slows the whole PC.
            #[cfg(windows)]
            let mut wait_until: Option<std::time::Instant> = None;
            #[cfg(windows)]
            let mut backoff = Duration::from_secs(0);
            loop {
            std::thread::sleep(Duration::from_millis(1000));
            tick = tick.wrapping_add(1);
            let s = settings();
            if !s.on {
                continue;
            }
            #[cfg(windows)]
            if tick % 2 == 0 && !GAVE_UP.load(Ordering::SeqCst) && wait_until.map_or(true, |t| std::time::Instant::now() >= t) {
                if let Some(w) = app_handle().and_then(|a| a.get_webview_window("wallpaper")) {
                    match unsafe { win::check(&w) } {
                        Ok(()) => {
                            set_status("showing", String::new());
                            last_reason.clear();
                            if !backoff.is_zero() && fixes.is_empty() {
                                backoff = Duration::from_secs(0);
                            }
                            wait_until = None;
                        }
                        Err((reason, by)) => {
                            if reason != last_reason {
                                crate::log(&format!("wallpaper: {reason}; putting it back"));
                                last_reason = reason.clone();
                            }
                            let now = std::time::Instant::now();
                            fixes.retain(|t| now.duration_since(*t) < Duration::from_secs(60));
                            fixes.push(now);
                            if fixes.len() > 4 && !by.is_empty() {
                                // It keeps coming back: say so instead of flickering with it.
                                crate::log(&format!("wallpaper: {by} keeps covering it; leaving it until the wallpaper settings change"));
                                set_status("covered", by);
                                GAVE_UP.store(true, Ordering::SeqCst);
                            } else if fixes.len() > 3 {
                                backoff = (backoff * 2).clamp(Duration::from_secs(30), Duration::from_secs(600));
                                wait_until = Some(now + backoff);
                                fixes.clear();
                                last_reason.clear();
                                crate::log(&format!("wallpaper: it keeps falling out ({reason}); trying again in {} s, not every 2 s", backoff.as_secs()));
                                unsafe { win::attach(&w) };
                            } else {
                                unsafe { win::attach(&w) };
                            }
                        }
                    }
                }
            }
            #[cfg(windows)]
            let covered = unsafe { crate::island::maximized_in_front() || crate::coach::full_screen_app() };
            #[cfg(target_os = "macos")]
            let covered = crate::mac_switch::front_fills_screen();
            #[cfg(not(any(windows, target_os = "macos")))]
            let covered = false;
            let pause = (covered && s.pause_covered) || (s.pause_focus && app_in_front());
            if PAUSED.swap(pause, Ordering::SeqCst) != pause {
                if let Some(app) = app_handle() {
                    let _ = app.emit_to("wallpaper", "ck://wallpaper-pause", pause);
                }
            }
            }
        })
        .ok();
}

fn clean_name(name: &str) -> String {
    let base = Path::new(name).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let safe: String = base.chars().map(|c| if c.is_alphanumeric() || "-_. ".contains(c) { c } else { '_' }).collect();
    safe.trim().trim_start_matches('.').chars().take(90).collect()
}

fn ext_ok(name: &str) -> bool {
    let e = Path::new(name).extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    KINDS.contains(&e.as_str())
}

fn is_video(name: &str) -> bool {
    let n = name.to_lowercase();
    n.ends_with(".mp4") || n.ends_with(".webm") || n.ends_with(".mov")
}

/// What `ckwall://` serves: a file in the wallpapers folder, by name only, with byte ranges
/// (videos ask for them to start playing before the whole file is read).
pub fn serve(req: &tauri::http::Request<Vec<u8>>) -> tauri::http::Response<Vec<u8>> {
    use std::io::{Read, Seek, SeekFrom};
    use tauri::http::Response;
    let not_found = || Response::builder().status(404).body(Vec::new()).unwrap();
    let raw = req.uri().path().trim_start_matches('/');
    let name = percent_decode(raw);
    let clean = clean_name(&name);
    if clean.is_empty() || clean != name || !ext_ok(&clean) {
        return not_found();
    }
    let path = dir().join(&clean);
    let Ok(mut f) = std::fs::File::open(&path) else { return not_found() };
    let len = f.metadata().map(|m| m.len()).unwrap_or(0);
    let mime = match Path::new(&clean).extension().map(|e| e.to_string_lossy().to_lowercase()).as_deref() {
        Some("mp4") => "video/mp4",
        Some("webm") => "video/webm",
        Some("mov") => "video/quicktime",
        Some("png") => "image/png",
        Some("gif") => "image/gif",
        _ => "image/jpeg",
    };
    let range = req.headers().get("range").and_then(|v| v.to_str().ok()).and_then(|r| r.strip_prefix("bytes=")).and_then(|r| {
        let (a, b) = r.split_once('-')?;
        let start: u64 = a.trim().parse().ok()?;
        let end: u64 = if b.trim().is_empty() { len.saturating_sub(1) } else { b.trim().parse().ok()? };
        Some((start, end.min(len.saturating_sub(1))))
    });
    match range {
        Some((start, end)) if start <= end && start < len => {
            // At most 4 MB a piece: the player asks for the next one.
            let end = end.min(start + 4 * 1024 * 1024 - 1);
            let mut buf = vec![0u8; (end - start + 1) as usize];
            if f.seek(SeekFrom::Start(start)).is_err() || f.read_exact(&mut buf).is_err() {
                return not_found();
            }
            Response::builder()
                .status(206)
                .header("Content-Type", mime)
                .header("Accept-Ranges", "bytes")
                .header("Content-Range", format!("bytes {start}-{end}/{len}"))
                .header("Content-Length", buf.len().to_string())
                .body(buf)
                .unwrap()
        }
        _ => {
            if len > 32 * 1024 * 1024 {
                // A big video without a range: hand over the start, and say ranges work.
                let mut buf = vec![0u8; 4 * 1024 * 1024];
                let n = f.read(&mut buf).unwrap_or(0);
                buf.truncate(n);
                return Response::builder()
                    .status(206)
                    .header("Content-Type", mime)
                    .header("Accept-Ranges", "bytes")
                    .header("Content-Range", format!("bytes 0-{}/{len}", n.saturating_sub(1)))
                    .body(buf)
                    .unwrap();
            }
            let mut buf = Vec::with_capacity(len as usize);
            let _ = f.read_to_end(&mut buf);
            Response::builder().status(200).header("Content-Type", mime).header("Accept-Ranges", "bytes").body(buf).unwrap()
        }
    }
}

fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

// ------------------------------------------------------------------ commands

#[tauri::command]
pub fn wallpaper_info() -> WallpaperSettings {
    settings()
}

/// Is it paused right now (a maximized window or a game in front)?
#[tauri::command]
pub fn wallpaper_paused() -> bool {
    PAUSED.load(Ordering::SeqCst)
}

/// Your own wallpapers (in Cat Key's wallpapers folder).
#[tauri::command]
pub fn wallpaper_files() -> Vec<WallFile> {
    let mut out: Vec<WallFile> = std::fs::read_dir(dir())
        .map(|rd| {
            rd.flatten()
                .filter_map(|e| {
                    let name = e.file_name().to_string_lossy().to_string();
                    if !ext_ok(&name) {
                        return None;
                    }
                    let bytes = e.metadata().map(|m| m.len()).unwrap_or(0);
                    Some(WallFile { video: is_video(&name), name, bytes })
                })
                .collect()
        })
        .unwrap_or_default();
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    out
}

/// Copy a video or picture you picked into the wallpapers folder. Returns its name there.
#[tauri::command]
pub async fn wallpaper_add_file(path: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let src = PathBuf::from(&path);
        let name = clean_name(&path);
        if !ext_ok(&name) {
            return Err("Pick an MP4, WebM or MOV video, or a JPG, PNG or GIF picture.".into());
        }
        let len = std::fs::metadata(&src).map(|m| m.len()).map_err(|_| "Couldn't read that file.".to_string())?;
        if len > MAX_BYTES {
            return Err("That one is over 600 MB. Pick a smaller video.".into());
        }
        let to = dir().join(&name);
        std::fs::copy(&src, &to).map_err(|e| format!("Couldn't copy it: {e}"))?;
        Ok(name)
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Download a video or picture from a link (a direct https link to the file).
#[tauri::command]
pub async fn wallpaper_download(url: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let url = url.trim().to_string();
        if !url.starts_with("https://") {
            return Err("Paste an https:// link straight to an MP4, WebM or picture.".into());
        }
        let last = url.split(['?', '#']).next().unwrap_or("").rsplit('/').next().unwrap_or("").to_string();
        let mut name = clean_name(&percent_decode(&last));
        if !ext_ok(&name) {
            let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
            name = format!("wallpaper-{secs}.mp4");
        }
        let to = dir().join(&name);
        #[cfg(windows)]
        let mut cmd = {
            use std::os::windows::process::CommandExt;
            let mut c = std::process::Command::new("curl.exe");
            c.creation_flags(0x0800_0000);
            c
        };
        #[cfg(not(windows))]
        let mut cmd = std::process::Command::new("/usr/bin/curl");
        let st = cmd
            .args(["-sS", "-L", "--fail", "-m", "900", "--max-filesize", &MAX_BYTES.to_string(), "-o"])
            .arg(&to)
            .arg(&url)
            .stdin(std::process::Stdio::null())
            .status()
            .map_err(|e| format!("Couldn't start the download: {e}"))?;
        let size = std::fs::metadata(&to).map(|m| m.len()).unwrap_or(0);
        if !st.success() || size < 10_000 {
            let _ = std::fs::remove_file(&to);
            return Err("That link didn't give a video or picture. Use the direct download link (it ends in .mp4 or .webm).".into());
        }
        // A web page instead of a video: it starts with "<".
        let head = std::fs::read(&to).map(|b| b.iter().take(64).copied().collect::<Vec<u8>>()).unwrap_or_default();
        if head.iter().find(|c| !c.is_ascii_whitespace()) == Some(&b'<') {
            let _ = std::fs::remove_file(&to);
            return Err("That link opens a web page, not the video itself. On the page, copy the download button's link instead.".into());
        }
        Ok(name)
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Pick a video or picture on this computer and copy it in. None: the picker was closed.
#[tauri::command]
pub async fn wallpaper_pick(app: AppHandle) -> Result<Option<String>, String> {
    use tauri_plugin_dialog::DialogExt;
    let picked = tauri::async_runtime::spawn_blocking(move || {
        app.dialog().file().set_title("A video or picture for your wallpaper").add_filter("Video or picture", &KINDS).blocking_pick_file()
    })
    .await
    .map_err(|e| e.to_string())?;
    let Some(file) = picked else { return Ok(None) };
    let path = file.into_path().map_err(|e| e.to_string())?;
    wallpaper_add_file(path.to_string_lossy().to_string()).await.map(Some)
}

#[tauri::command]
pub fn wallpaper_remove(name: String) -> Result<(), String> {
    let clean = clean_name(&name);
    if clean != name || !ext_ok(&clean) {
        return Err("Not one of yours.".into());
    }
    std::fs::remove_file(dir().join(clean)).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn wallpaper_open_folder() -> Result<(), String> {
    #[cfg(any(windows, target_os = "macos"))]
    {
        crate::win::open_path(&dir().to_string_lossy())
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        Err("Windows only.".into())
    }
}

#[cfg(windows)]
mod win {
    use std::ptr::null;
    use tauri::WebviewWindow;
    use windows_sys::core::BOOL;
    use windows_sys::Win32::Foundation::{HWND, LPARAM};
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    unsafe extern "system" fn find_worker(top: HWND, lp: LPARAM) -> BOOL {
        let shell = wide("SHELLDLL_DefView");
        let worker = wide("WorkerW");
        if !FindWindowExW(top, std::ptr::null_mut(), shell.as_ptr(), null()).is_null() {
            // The WorkerW right after the one holding the icons is the wallpaper's layer.
            let w = FindWindowExW(std::ptr::null_mut(), top, worker.as_ptr(), null());
            if !w.is_null() {
                *(lp as *mut HWND) = w;
                return 0;
            }
        }
        1
    }

    /// Windows 11 24H2 and later draw the desktop differently ("Progman" has no picture of
    /// its own any more, the icons are a see-through layer, and the wallpaper is a WorkerW
    /// under them, all inside Progman). Then the wallpaper window goes inside Progman too,
    /// right under the icons and over Windows' own wallpaper.
    unsafe fn raised_desktop(progman: HWND) -> bool {
        GetWindowLongPtrW(progman, GWL_EXSTYLE) as u32 & WS_EX_NOREDIRECTIONBITMAP != 0
    }

    /// The window behind the desktop icons where the wallpaper is drawn (older Windows), or
    /// Progman and its icon layer (24H2 and later).
    unsafe fn wallpaper_layer() -> (HWND, Option<(HWND, HWND)>) {
        let progman = FindWindowW(wide("Progman").as_ptr(), null());
        if progman.is_null() {
            return (std::ptr::null_mut(), None);
        }
        // Ask the desktop to split the wallpaper into its own layer (what every live-wallpaper app does).
        let mut res: usize = 0;
        SendMessageTimeoutW(progman, 0x052C, 0xD, 0x1, SMTO_NORMAL, 1000, &mut res);
        SendMessageTimeoutW(progman, 0x052C, 0, 0, SMTO_NORMAL, 1000, &mut res);
        if raised_desktop(progman) {
            let icons = FindWindowExW(progman, std::ptr::null_mut(), wide("SHELLDLL_DefView").as_ptr(), null());
            let worker = FindWindowExW(progman, std::ptr::null_mut(), wide("WorkerW").as_ptr(), null());
            return (progman, Some((icons, worker)));
        }
        // Windows 11 before 24H2 with the layer inside Progman.
        let child = FindWindowExW(progman, std::ptr::null_mut(), wide("WorkerW").as_ptr(), null());
        if !child.is_null() {
            return (child, None);
        }
        let mut found: HWND = std::ptr::null_mut();
        EnumWindows(Some(find_worker), &mut found as *mut HWND as LPARAM);
        (found, None)
    }

    /// The new desktop: don't redraw Windows' wallpaper (that would take its layer away).
    pub unsafe fn new_desktop() -> bool {
        let progman = FindWindowW(wide("Progman").as_ptr(), null());
        !progman.is_null() && raised_desktop(progman)
    }

    /// The layer as it is now, without asking the desktop to make one (for the check).
    unsafe fn layer_now() -> (HWND, Option<HWND>) {
        let progman = FindWindowW(wide("Progman").as_ptr(), null());
        if progman.is_null() {
            return (std::ptr::null_mut(), None);
        }
        if raised_desktop(progman) {
            let icons = FindWindowExW(progman, std::ptr::null_mut(), wide("SHELLDLL_DefView").as_ptr(), null());
            return (progman, Some(icons));
        }
        let child = FindWindowExW(progman, std::ptr::null_mut(), wide("WorkerW").as_ptr(), null());
        if !child.is_null() {
            return (child, None);
        }
        let mut found: HWND = std::ptr::null_mut();
        EnumWindows(Some(find_worker), &mut found as *mut HWND as LPARAM);
        (found, None)
    }

    /// Which app a window belongs to, by name: "Lively Wallpaper", "Wallpaper Engine", or its exe.
    unsafe fn owner_name(h: HWND) -> String {
        let mut pid = 0u32;
        GetWindowThreadProcessId(h, &mut pid);
        let exe = crate::win::process_path(pid).map(|p| crate::win::file_name_lower(&p)).unwrap_or_default();
        if exe.contains("lively") || exe == "mpv.exe" {
            "Lively Wallpaper".into()
        } else if exe.starts_with("wallpaper32") || exe.starts_with("wallpaper64") || exe.starts_with("webwallpaper") {
            "Wallpaper Engine".into()
        } else if exe == "explorer.exe" {
            String::new()
        } else {
            exe
        }
    }

    unsafe fn class_of(h: HWND) -> String {
        let mut buf = [0u16; 128];
        let n = GetClassNameW(h, buf.as_mut_ptr(), buf.len() as i32);
        String::from_utf16_lossy(&buf[..n.max(0) as usize])
    }

    /// Is the wallpaper where it should be? Err((what's wrong, the app covering it)).
    pub unsafe fn check(w: &WebviewWindow) -> Result<(), (String, String)> {
        let Ok(h) = w.hwnd() else { return Ok(()) };
        let hwnd = h.0 as HWND;
        let (layer, icons) = layer_now();
        if layer.is_null() {
            return Err(("there's no desktop layer".into(), String::new()));
        }
        if GetParent(hwnd) != layer {
            return Err(("it isn't in the desktop layer any more".into(), String::new()));
        }
        if IsWindowVisible(hwnd) == 0 {
            return Err(("it was hidden".into(), String::new()));
        }
        // On the new desktop only the icons go over it; on the old one, nothing does.
        let above = GetWindow(hwnd, GW_HWNDPREV);
        if !above.is_null() && Some(above) != icons && IsWindowVisible(above) != 0 {
            let by = owner_name(above);
            return Err((format!("a {} window{} covers it", class_of(above), if by.is_empty() { String::new() } else { format!(" from {by}") }), by));
        }
        Ok(())
    }

    /// Put the wallpaper window into that layer, over the main screen.
    pub unsafe fn attach(w: &WebviewWindow) {
        let Ok(h) = w.hwnd() else { return };
        let hwnd = h.0 as HWND;
        let (layer, raised) = wallpaper_layer();
        if layer.is_null() {
            crate::log("wallpaper: no wallpaper layer found");
            super::set_status("no-layer", String::new());
            return;
        }
        let style = GetWindowLongPtrW(hwnd, GWL_STYLE);
        SetWindowLongPtrW(hwnd, GWL_STYLE, (style & !((WS_POPUP | WS_CAPTION | WS_THICKFRAME) as isize)) | WS_CHILD as isize);
        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let mut ex2 = ex | (WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW) as isize;
        if raised.is_some() {
            // A layered child, fully opaque: what the new desktop composes under its icons.
            ex2 |= WS_EX_LAYERED as isize;
        }
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex2);
        if raised.is_some() {
            SetLayeredWindowAttributes(hwnd, 0, 255, LWA_ALPHA);
        }
        SetParent(hwnd, layer);
        // The layer spans every screen, from the left-most one: the main screen sits at (0,0)
        // of the virtual screen, so its place inside the layer is minus that origin.
        let vx = GetSystemMetrics(SM_XVIRTUALSCREEN);
        let vy = GetSystemMetrics(SM_YVIRTUALSCREEN);
        let (mw, mh) = (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN));
        SetWindowPos(hwnd, std::ptr::null_mut(), -vx, -vy, mw, mh, SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED | SWP_SHOWWINDOW);
        if let Some((icons, worker)) = raised {
            // Right under the icons, and Windows' wallpaper (the WorkerW) at the very back.
            if !icons.is_null() {
                SetWindowPos(hwnd, icons, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
            }
            if !worker.is_null() {
                SetWindowPos(worker, HWND_BOTTOM, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
            }
        }
        ShowWindow(hwnd, SW_SHOWNA);
        super::set_status("showing", String::new());
        // What else lives in the layer (another wallpaper app shows up here).
        let mut others = Vec::new();
        let mut c = GetWindow(layer, GW_CHILD);
        while !c.is_null() && others.len() < 8 {
            if c != hwnd {
                let by = owner_name(c);
                others.push(format!("{}{}", class_of(c), if by.is_empty() { String::new() } else { format!(" ({by})") }));
            }
            c = GetWindow(c, GW_HWNDNEXT);
        }
        crate::log(&format!(
            "wallpaper: in the desktop layer{}, {mw}x{mh} at {},{}; also there: {}",
            if raised.is_some() { " (the new desktop: inside Progman, under the icons)" } else { "" },
            -vx,
            -vy,
            if others.is_empty() { "nothing".to_string() } else { others.join(", ") }
        ));
    }

    /// Redraw the desktop's own wallpaper (after ours goes away).
    pub unsafe fn repaint_desktop() {
        if new_desktop() {
            return;
        }
        let mut buf = [0u16; 1024];
        if SystemParametersInfoW(SPI_GETDESKWALLPAPER, buf.len() as u32, buf.as_mut_ptr() as *mut _, 0) != 0 {
            SystemParametersInfoW(SPI_SETDESKWALLPAPER, 0, buf.as_mut_ptr() as *mut _, 0);
        }
    }
}

/// Is some app's window in front (anything but the desktop, the taskbar or Cat Key)? With
/// "Pause while an app is in front", the wallpaper only moves while you're on the desktop.
#[cfg(windows)]
fn app_in_front() -> bool {
    use windows_sys::Win32::System::Threading::GetCurrentProcessId;
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetClassNameW, GetForegroundWindow, GetWindowThreadProcessId, IsIconic, IsWindowVisible};
    unsafe {
        let fg = GetForegroundWindow();
        if fg.is_null() || IsWindowVisible(fg) == 0 || IsIconic(fg) != 0 {
            return false;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(fg, &mut pid);
        if pid == GetCurrentProcessId() {
            return false;
        }
        let mut buf = [0u16; 64];
        let n = GetClassNameW(fg, buf.as_mut_ptr(), buf.len() as i32).max(0) as usize;
        let class = String::from_utf16_lossy(&buf[..n]);
        !matches!(class.as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd" | "NotifyIconOverflowWindow" | "TopLevelWindowForOverflowXamlIsland")
    }
}

#[cfg(target_os = "macos")]
fn app_in_front() -> bool {
    let Some(pid) = crate::mac_switch::front_pid() else { return false };
    // Finder in front with no window open is just the desktop.
    !crate::mac_switch::windows_on_screen(pid).is_empty()
}

#[cfg(not(any(windows, target_os = "macos")))]
fn app_in_front() -> bool {
    false
}
