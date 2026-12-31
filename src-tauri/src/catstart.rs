//! Cat Start: the Cat Taskbar's own Start. A black window that rises above the taskbar with
//! a cat's eye that blinks, a search box, your pinned apps, recent files, every app A–Z and
//! the power buttons. The Start button opens it, and so does the Windows key pressed alone
//! (while the Cat Taskbar is in the taskbar's place); click away or press Esc and it goes.
//! On a Mac the cat's nose on the Cat Dock opens it: your apps from Applications, the files
//! you opened lately (from Spotlight), and sleep, lock, log out, restart and shut down.

use catkey_core::config::DockPin;
use serde::Serialize;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

/// The window, in CSS pixels.
const W: f64 = 660.0;
const H: f64 = 720.0;

static APP: Mutex<Option<AppHandle>> = Mutex::new(None);
static BUILDING: AtomicBool = AtomicBool::new(false);
/// When it was last hidden (ms since start): a click on the Start button that took the focus
/// away from it shouldn't open it again straight away.
static HIDDEN_AT: AtomicU64 = AtomicU64::new(0);
static APPS: Mutex<Option<Vec<StartApp>>> = Mutex::new(None);

pub(crate) fn now_ms() -> u64 {
    static T0: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    T0.get_or_init(std::time::Instant::now).elapsed().as_millis() as u64
}

pub fn start(app: &AppHandle) {
    *APP.lock().unwrap() = Some(app.clone());
    #[cfg(windows)]
    spawn!(watch_windows_start);
}

/// Until when Windows' own Start may open (asked for with Cat Start's Windows Start button).
static ALLOW_WIN_START: AtomicU64 = AtomicU64::new(0);

/// While the Windows key is Cat Key's (it opens the paw switcher, or Cat Start in the Cat
/// Taskbar's place), Windows' own Start must not open by itself. It still could: a Windows key
/// the keyboard hook never saw (pressed over a window that runs as administrator, or while
/// Windows had let go of the hook for a moment), or a click on Windows' hidden taskbar. When
/// it shows up uninvited it's closed at once, and what the Windows key opens comes instead.
/// Right after a Windows key it's looked for every 25 ms, so it's gone before it's seen.
#[cfg(windows)]
fn watch_windows_start() {
    use windows_sys::Win32::System::SystemInformation::GetTickCount;
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetClassNameW, GetForegroundWindow, GetWindowTextW, GetWindowThreadProcessId};
    let mut prev: usize = 0;
    loop {
        let now_t = unsafe { GetTickCount() };
        let lately = |at: u32, ms: u32| at != 0 && now_t.wrapping_sub(at) < ms;
        let keen = lately(crate::hook::WIN_UP_AT.load(Ordering::SeqCst), 2500) || lately(crate::hook::RAW_WIN_UP_AT.load(Ordering::SeqCst), 2500);
        std::thread::sleep(Duration::from_millis(if keen { 25 } else { 120 }));
        let paw = crate::hook::WIN_PAW.load(Ordering::SeqCst);
        if !paw && !(crate::taskbar::replacing() && crate::hook::WIN_START.load(Ordering::SeqCst)) {
            prev = 0;
            continue;
        }
        let fg = unsafe { GetForegroundWindow() };
        if fg as usize == prev {
            continue;
        }
        prev = fg as usize;
        if fg.is_null() {
            continue;
        }
        let (class, title, exe) = unsafe {
            let mut buf = [0u16; 128];
            let n = GetClassNameW(fg, buf.as_mut_ptr(), buf.len() as i32);
            let class = String::from_utf16_lossy(&buf[..n.max(0) as usize]);
            let n = GetWindowTextW(fg, buf.as_mut_ptr(), buf.len() as i32);
            let title = String::from_utf16_lossy(&buf[..n.max(0) as usize]);
            let mut pid = 0u32;
            GetWindowThreadProcessId(fg, &mut pid);
            (class, title, crate::win::window_exe(fg, pid).unwrap_or_default())
        };
        if class != "Windows.UI.Core.CoreWindow" {
            continue;
        }
        let host = matches!(exe.as_str(), "startmenuexperiencehost.exe" | "searchhost.exe" | "searchapp.exe");
        let now_t = unsafe { GetTickCount() };
        let lately = |at: u32, ms: u32| at != 0 && now_t.wrapping_sub(at) < ms;
        // "Start", or "Search" (newer Windows shows its Start under that name too). Search asked
        // for on purpose (Win+S, Win+Q) went with another key, which the check below lets be.
        let start = host && (title == "Start" || title == "Search");
        let combo = lately(crate::hook::WIN_COMBO_AT.load(Ordering::SeqCst), 1500) || lately(crate::hook::RAW_WIN_COMBO_AT.load(Ordering::SeqCst), 1500);
        if !start || combo || now_ms() < ALLOW_WIN_START.load(Ordering::SeqCst) {
            continue;
        }
        crate::win::tap_key(0x1B, false);
        // A Windows key it slipped past may still be down as far as Windows knows.
        crate::hook::unstick_win();
        // Make sure it went: Esc can land while it's still opening.
        for _ in 0..3 {
            std::thread::sleep(Duration::from_millis(90));
            if unsafe { GetForegroundWindow() } != fg {
                break;
            }
            crate::win::tap_key(0x1B, false);
        }
        prev = 0;
        if paw {
            // The Windows key brings up the paw switcher: Cat Start never opens from it. The
            // keyboard itself says so even when the press slipped past the hook.
            let from_key = lately(crate::hook::WIN_UP_AT.load(Ordering::SeqCst), 1500) || lately(crate::hook::RAW_WIN_UP_AT.load(Ordering::SeqCst), 1500);
            crate::log(&format!("cat start: Windows' own Start opened by itself ({exe} \"{title}\"); closed it{}", if from_key { ", the paw switcher instead" } else { "" }));
            if from_key {
                std::thread::sleep(Duration::from_millis(40));
                crate::switcher::show_near();
            }
            continue;
        }
        crate::log(&format!("cat start: Windows' own Start opened by itself ({exe} \"{title}\"); closed it, Cat Start instead"));
        std::thread::sleep(Duration::from_millis(140));
        show_now();
    }
}

/// Open Cat Start (never close it), even straight after it was hidden.
#[cfg_attr(not(windows), allow(dead_code))]
fn show_now() {
    spawn!(|| {
        let Some(app) = app_handle() else { return };
        if app.get_webview_window("catstart").map(|w| w.is_visible().unwrap_or(false)).unwrap_or(false) {
            return;
        }
        HIDDEN_AT.store(0, Ordering::SeqCst);
        toggle_now();
    });
}

fn app_handle() -> Option<AppHandle> {
    APP.lock().ok()?.clone()
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct StartApp {
    pub name: String,
    /// What opens it: a program's path, or a link like ms-settings:.
    pub path: String,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct RecentFile {
    pub name: String,
    pub path: String,
    /// Seconds since it was opened.
    pub ago: u64,
    pub dir: bool,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct StartInfo {
    pub pins: Vec<DockPin>,
    pub recent: Vec<RecentFile>,
}

fn build(app: &AppHandle) -> Option<WebviewWindow> {
    if BUILDING.swap(true, Ordering::SeqCst) {
        return None;
    }
    let b = WebviewWindowBuilder::new(app, "catstart", WebviewUrl::App("catstart.html".into()))
        .additional_browser_args(crate::WEB_ARGS)
        .title("Cat Start")
        .inner_size(W, H)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .focused(true)
        .visible(false);
    let w = b.build().map_err(|e| crate::log(&format!("cat start window: {e}"))).ok();
    BUILDING.store(false, Ordering::SeqCst);
    let w = w?;
    #[cfg(windows)]
    crate::dock_drop::tool_window(&w);
    // At the Cat Dock's height, on whichever Space you're on.
    #[cfg(target_os = "macos")]
    crate::mac_win::set_layer(
        &w,
        crate::mac_win::level::DOCK,
        crate::mac_win::behavior::ALL_SPACES | crate::mac_win::behavior::FULL_SCREEN_AUX | crate::mac_win::behavior::IGNORES_CYCLE,
    );
    std::thread::sleep(Duration::from_millis(350));
    Some(w)
}

/// Above the Cat Taskbar, in the middle of the main screen (or beside it, on a side edge).
fn place(w: &WebviewWindow) {
    let Some(m) = w.primary_monitor().ok().flatten() else { return };
    let k = m.scale_factor();
    let (mx, my, mw, mh) = (m.position().x as f64, m.position().y as f64, m.size().width as f64, m.size().height as f64);
    let s = crate::appdock::settings();
    // The Mac's Cat Dock is a dock (taller than the taskbar) wherever it is.
    let tall_dock = cfg!(target_os = "macos") || !s.replace;
    let gap = (if tall_dock { 84.0 } else { 62.0 }) * k;
    // A small screen: shorter, so it never covers the bar it opens from.
    let (ww, hh) = (W * k, (H * k).min(mh - gap - 36.0 * k).max(420.0 * k));
    let (x, y) = match s.edge.as_str() {
        "left" => (mx + gap, my + mh - hh - 12.0 * k),
        "right" => (mx + mw - ww - gap, my + mh - hh - 12.0 * k),
        _ => (mx + (mw - ww) / 2.0, my + mh - hh - gap),
    };
    let _ = w.set_size(PhysicalSize::new(ww.round() as u32, hh.round() as u32));
    let _ = w.set_position(PhysicalPosition::new(x.round() as i32, y.round() as i32));
}

/// Open it (or close it, if it's open). Always from a thread of its own: the Start button
/// asks for this from its page, and on Windows a window made while the app is answering a
/// page never finishes being made, and nothing else reaches the app after that (no windows,
/// no pictures, no settings) until it's restarted.
pub fn toggle() {
    spawn!(toggle_now);
}

fn toggle_now() {
    let Some(app) = app_handle() else { return };
    if !cfg!(any(windows, target_os = "macos")) {
        return;
    }
    let w = match app.get_webview_window("catstart") {
        Some(w) => w,
        None => match build(&app) {
            Some(w) => w,
            None => return,
        },
    };
    if w.is_visible().unwrap_or(false) {
        hide_window(&w);
        return;
    }
    // Clicking the Start button while it's open first takes the focus away (which hides it):
    // that click mustn't open it again.
    let hid = HIDDEN_AT.load(Ordering::SeqCst);
    if hid != 0 && now_ms().saturating_sub(hid) < 250 {
        return;
    }
    place(&w);
    let _ = w.show();
    let _ = w.set_focus();
    #[cfg(windows)]
    if let Ok(h) = w.hwnd() {
        unsafe {
            windows_sys::Win32::UI::WindowsAndMessaging::SetForegroundWindow(h.0 as windows_sys::Win32::Foundation::HWND);
        }
    }
    let _ = app.emit_to("catstart", "ck://catstart-open", ());
    let _ = app.emit_to("appdock", "ck://catstart", true);
}

fn hide_window(w: &WebviewWindow) {
    let _ = w.hide();
    HIDDEN_AT.store(now_ms().max(1), Ordering::SeqCst);
    if let Some(app) = app_handle() {
        let _ = app.emit_to("appdock", "ck://catstart", false);
    }
}

/// The Windows key, pressed and let go on its own (from the keyboard hook's thread).
#[cfg_attr(not(windows), allow(dead_code))]
pub fn from_win_key() {
    toggle();
}

// ------------------------------------------------------------------ what it lists

/// Every app (from the Start menu's shortcuts), plus Windows' own that have no shortcut.
fn all_apps() -> Vec<StartApp> {
    if let Some(a) = APPS.lock().ok().and_then(|g| g.clone()) {
        return a;
    }
    #[cfg(any(windows, target_os = "macos"))]
    let mut out: Vec<StartApp> = crate::win::installed_apps().into_iter().map(|a| StartApp { name: a.name, path: a.path }).collect();
    #[cfg(not(any(windows, target_os = "macos")))]
    let mut out: Vec<StartApp> = Vec::new();
    #[cfg(target_os = "macos")]
    for (name, path) in [("Cat Finder", "catkey:finder"), ("Finder", "/System/Library/CoreServices/Finder.app")] {
        if !out.iter().any(|a| a.name.eq_ignore_ascii_case(name)) {
            out.push(StartApp { name: name.into(), path: path.into() });
        }
    }
    // Everything else Windows' own Start lists: Store apps (Media Player, Sticky Notes…) and
    // apps whose shortcut the Start-menu folders don't hold or share with another app.
    #[cfg(windows)]
    {
        let before = out.len();
        let mut names: std::collections::HashSet<String> = out.iter().map(|a| a.name.to_lowercase()).collect();
        for (name, id) in crate::win::start_apps() {
            let name = name.trim().to_string();
            if catkey_core::appscan::skip_name(&name) || !catkey_core::appscan::app_id_is_app(&id) || !names.insert(name.to_lowercase()) {
                continue;
            }
            out.push(StartApp { name, path: format!("shell:AppsFolder\\{id}") });
        }
        static SAID: AtomicBool = AtomicBool::new(false);
        if !SAID.swap(true, Ordering::SeqCst) {
            crate::log(&format!("cat start: {} apps ({} from the Start menu's shortcuts, {} more from Windows' own list)", out.len(), before, out.len() - before));
        }
    }
    #[cfg(not(target_os = "macos"))]
    let win = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
    #[cfg(not(target_os = "macos"))]
    for (name, path) in [
        ("Cat Finder", "catkey:finder".to_string()),
        ("Settings", "ms-settings:".to_string()),
        ("File Explorer", format!("{win}\\explorer.exe")),
        ("Calculator", format!("{win}\\System32\\calc.exe")),
        ("Notepad", format!("{win}\\System32\\notepad.exe")),
        ("Task Manager", format!("{win}\\System32\\Taskmgr.exe")),
        ("Microsoft Store", "ms-windows-store:".to_string()),
    ] {
        if !out.iter().any(|a| a.name.eq_ignore_ascii_case(name)) {
            out.push(StartApp { name: name.into(), path });
        }
    }
    out.sort_by_key(|a| a.name.to_lowercase());
    if let Ok(mut g) = APPS.lock() {
        *g = Some(out.clone());
    }
    out
}

/// Recently opened files and folders (Windows keeps shortcuts to them), newest first.
fn recent(limit: usize) -> Vec<RecentFile> {
    #[cfg(windows)]
    {
        let Ok(appdata) = std::env::var("APPDATA") else { return Vec::new() };
        let dir = std::path::Path::new(&appdata).join("Microsoft\\Windows\\Recent");
        let Ok(rd) = std::fs::read_dir(&dir) else { return Vec::new() };
        let mut links: Vec<(std::time::SystemTime, std::path::PathBuf)> = rd
            .flatten()
            .filter(|e| e.path().extension().is_some_and(|x| x.eq_ignore_ascii_case("lnk")))
            .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
            .collect();
        links.sort_by(|a, b| b.0.cmp(&a.0));
        let mut out = Vec::new();
        for (when, lnk) in links.into_iter().take(limit * 3) {
            let Some(target) = crate::win::shortcut_target(&lnk) else { continue };
            let p = std::path::Path::new(&target);
            if !p.exists() || out.iter().any(|r: &RecentFile| r.path.eq_ignore_ascii_case(&target)) {
                continue;
            }
            let name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| target.clone());
            let ago = when.elapsed().map(|d| d.as_secs()).unwrap_or(0);
            out.push(RecentFile { name, path: target.clone(), ago, dir: p.is_dir() });
            if out.len() >= limit {
                break;
            }
        }
        out
    }
    #[cfg(target_os = "macos")]
    {
        crate::mac_meta::recent(limit)
            .into_iter()
            .map(|(path, ago, dir)| {
                let name = std::path::Path::new(&path).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| path.clone());
                RecentFile { name, dir, path, ago: ago as u64 }
            })
            .collect()
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = limit;
        Vec::new()
    }
}

/// First open: a few pins everyone has.
fn seed_pins(app: &AppHandle) -> Vec<DockPin> {
    let state = app.state::<crate::app::AppState>();
    let mut cfg = state.config.lock().unwrap().clone();
    if cfg.settings.app_dock.start_seeded {
        return cfg.settings.app_dock.start_pins.clone();
    }
    let apps = all_apps();
    let mut pins: Vec<DockPin> = Vec::new();
    let mut add = |name: &str| {
        if let Some(a) = apps.iter().find(|a| a.name.eq_ignore_ascii_case(name)) {
            if !pins.iter().any(|p| p.path == a.path) {
                pins.push(DockPin { path: a.path.clone(), name: a.name.clone() });
            }
        }
    };
    let names: &[&str] = if cfg!(target_os = "macos") {
        &["Cat Finder", "Finder", "Safari", "Google Chrome", "Mail", "Calendar", "Notes", "Photos", "Music", "Spotify", "Visual Studio Code", "System Settings", "Activity Monitor"]
    } else {
        &["Cat Finder", "File Explorer", "Google Chrome", "Microsoft Edge", "Firefox", "Settings", "Calculator", "Notepad", "Spotify", "Discord", "Visual Studio Code", "Microsoft Store", "Task Manager"]
    };
    for n in names {
        add(n);
    }
    for a in cfg.settings.app_dock.pinned.iter() {
        if pins.len() >= 12 {
            break;
        }
        if !pins.iter().any(|p| p.path.eq_ignore_ascii_case(&a.path)) {
            pins.push(a.clone());
        }
    }
    cfg.settings.app_dock.start_pins = pins.clone();
    cfg.settings.app_dock.start_seeded = true;
    if let Ok(cfg) = crate::app::apply_config(app, cfg) {
        let _ = app.emit("ck://settings", &cfg.settings);
    }
    pins
}

// ------------------------------------------------------------------ Windows' own places

/// One of the system's own places: a Settings page, a Control Panel item, a tool.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct SysItem {
    pub name: String,
    /// "sys:<id>": Cat Start opens it by its id.
    pub path: String,
    /// Settings, Control Panel, Tool or Folder (shown under the name).
    pub kind: String,
    /// Other words people look for it by.
    pub keys: String,
    /// A file to take its icon from (none: the page draws one).
    pub icon: Option<String>,
}

/// (id, name, kind, other words, what opens it, its arguments).
#[cfg(not(target_os = "macos"))]
const SYSTEM: &[(&str, &str, &str, &str, &str, &str)] = &[
    ("settings", "Settings", "Settings", "windows settings preferences options", "ms-settings:", ""),
    ("display", "Display", "Settings", "screen resolution brightness scale monitor hdr", "ms-settings:display", ""),
    ("sound", "Sound", "Settings", "volume speakers microphone audio output input", "ms-settings:sound", ""),
    ("bluetooth", "Bluetooth & devices", "Settings", "bluetooth pair headphones devices mouse", "ms-settings:bluetooth", ""),
    ("wifi", "Wi-Fi", "Settings", "wifi wireless network internet", "ms-settings:network-wifi", ""),
    ("network", "Network & internet", "Settings", "ethernet vpn proxy ip airplane", "ms-settings:network", ""),
    ("update", "Windows Update", "Settings", "update upgrade patches", "ms-settings:windowsupdate", ""),
    ("apps", "Installed apps", "Settings", "uninstall remove programs apps features", "ms-settings:appsfeatures", ""),
    ("defaults", "Default apps", "Settings", "default browser open with", "ms-settings:defaultapps", ""),
    ("startup", "Startup apps", "Settings", "startup boot login launch", "ms-settings:startupapps", ""),
    ("personal", "Personalization", "Settings", "background wallpaper theme colors dark mode lock screen", "ms-settings:personalization", ""),
    ("notify", "Notifications", "Settings", "do not disturb focus alerts", "ms-settings:notifications", ""),
    ("power", "Power & battery", "Settings", "sleep battery power mode screen timeout", "ms-settings:powersleep", ""),
    ("storage", "Storage", "Settings", "disk space storage sense free up", "ms-settings:storagesense", ""),
    ("mouse", "Mouse", "Settings", "pointer cursor scroll speed touchpad", "ms-settings:mousetouchpad", ""),
    ("typing", "Typing", "Settings", "keyboard autocorrect spelling", "ms-settings:typing", ""),
    ("language", "Language & region", "Settings", "language region keyboard layout input", "ms-settings:regionlanguage", ""),
    ("time", "Date & time", "Settings", "clock time zone timezone", "ms-settings:dateandtime", ""),
    ("privacy", "Privacy & security", "Settings", "permissions camera microphone location", "ms-settings:privacy", ""),
    ("account", "Your account", "Settings", "user account sign-in password pin microsoft", "ms-settings:yourinfo", ""),
    ("printers", "Printers & scanners", "Settings", "printer scanner print", "ms-settings:printers", ""),
    ("night", "Night light", "Settings", "blue light warm", "ms-settings:nightlight", ""),
    ("multitask", "Multitasking", "Settings", "snap windows desktops alt tab", "ms-settings:multitasking", ""),
    ("access", "Accessibility", "Settings", "ease of access text size narrator magnifier", "ms-settings:easeofaccess", ""),
    ("recovery", "Recovery", "Settings", "reset this pc restore", "ms-settings:recovery", ""),
    ("about", "About this PC", "Settings", "system info specs pc name ram processor windows version", "ms-settings:about", ""),
    ("security", "Windows Security", "Settings", "antivirus defender virus firewall protection", "windowsdefender:", ""),
    ("control", "Control Panel", "Control Panel", "classic control cpl", "control.exe", ""),
    ("programs", "Programs and Features", "Control Panel", "uninstall programs add remove", "appwiz.cpl", ""),
    ("devices", "Device Manager", "Control Panel", "drivers hardware devices", "devmgmt.msc", ""),
    ("adapters", "Network Connections", "Control Panel", "adapters ethernet network ncpa", "ncpa.cpl", ""),
    ("soundcpl", "Sound devices", "Control Panel", "playback recording speakers mmsys", "mmsys.cpl", ""),
    ("powercpl", "Power Options", "Control Panel", "power plan battery lid", "powercfg.cpl", ""),
    ("sysprops", "System Properties", "Control Panel", "computer name remote system protection", "sysdm.cpl", ""),
    ("envvars", "Environment variables", "Control Panel", "path env advanced system settings", "SystemPropertiesAdvanced.exe", ""),
    ("mousecpl", "Mouse Properties", "Control Panel", "pointer double click speed", "main.cpl", ""),
    ("internet", "Internet Options", "Control Panel", "proxy inetcpl", "inetcpl.cpl", ""),
    ("users", "User Accounts", "Control Panel", "users accounts", "control.exe", "/name Microsoft.UserAccounts"),
    ("credentials", "Credential Manager", "Control Panel", "passwords saved credentials", "control.exe", "/name Microsoft.CredentialManager"),
    ("wintools", "Windows Tools", "Control Panel", "administrative tools admin", "control.exe", "admintools"),
    ("taskmgr", "Task Manager", "Tool", "processes performance end task", "Taskmgr.exe", ""),
    ("cmd", "Command Prompt", "Tool", "cmd terminal console", "cmd.exe", ""),
    ("pwsh", "Windows PowerShell", "Tool", "powershell terminal console", "WindowsPowerShell\\v1.0\\powershell.exe", ""),
    ("regedit", "Registry Editor", "Tool", "registry regedit", "regedit.exe", ""),
    ("services", "Services", "Tool", "services background", "services.msc", ""),
    ("events", "Event Viewer", "Tool", "logs events errors", "eventvwr.msc", ""),
    ("disks", "Disk Management", "Tool", "partitions drives format", "diskmgmt.msc", ""),
    ("compmgmt", "Computer Management", "Tool", "management", "compmgmt.msc", ""),
    ("tasks", "Task Scheduler", "Tool", "scheduled tasks", "taskschd.msc", ""),
    ("sysinfo", "System Information", "Tool", "msinfo hardware specs", "msinfo32.exe", ""),
    ("cleanup", "Disk Cleanup", "Tool", "cleanmgr free space temporary files", "cleanmgr.exe", ""),
    ("resmon", "Resource Monitor", "Tool", "resources cpu memory disk network", "resmon.exe", ""),
    ("run", "Run", "Tool", "run dialog win r", "explorer.exe", "shell:::{2559a1f3-21d7-11d4-bdaf-00c04f60b9f0}"),
    ("thispc", "This PC", "Folder", "my computer drives disks", "explorer.exe", "shell:MyComputerFolder"),
    ("downloads", "Downloads", "Folder", "downloaded", "explorer.exe", "shell:Downloads"),
    ("documents", "Documents", "Folder", "my documents", "explorer.exe", "shell:Personal"),
    ("bin", "Recycle Bin", "Folder", "trash deleted", "explorer.exe", "shell:RecycleBinFolder"),
    ("fonts", "Fonts", "Folder", "font typeface", "explorer.exe", "shell:Fonts"),
];

/// A Mac: System Settings' own pages, and its tools.
#[cfg(target_os = "macos")]
const SYSTEM: &[(&str, &str, &str, &str, &str, &str)] = &[
    ("settings", "System Settings", "Settings", "preferences options", "/System/Applications/System Settings.app", ""),
    ("wifi", "Wi-Fi", "Settings", "wireless network internet", "x-apple.systempreferences:com.apple.wifi-settings-extension", ""),
    ("bluetooth", "Bluetooth", "Settings", "pair headphones devices", "x-apple.systempreferences:com.apple.BluetoothSettings", ""),
    ("network", "Network", "Settings", "ethernet vpn proxy firewall", "x-apple.systempreferences:com.apple.Network-Settings.extension", ""),
    ("displays", "Displays", "Settings", "screen resolution brightness monitor", "x-apple.systempreferences:com.apple.Displays-Settings.extension", ""),
    ("sound", "Sound", "Settings", "volume speakers microphone audio output input", "x-apple.systempreferences:com.apple.Sound-Settings.extension", ""),
    ("keyboard", "Keyboard", "Settings", "typing shortcuts input sources", "x-apple.systempreferences:com.apple.Keyboard-Settings.extension", ""),
    ("trackpad", "Trackpad", "Settings", "gestures click scroll", "x-apple.systempreferences:com.apple.Trackpad-Settings.extension", ""),
    ("battery", "Battery", "Settings", "power energy low power", "x-apple.systempreferences:com.apple.Battery-Settings.extension", ""),
    ("privacy", "Privacy & Security", "Settings", "permissions accessibility input monitoring camera microphone", "x-apple.systempreferences:com.apple.settings.PrivacySecurity.extension", ""),
    ("update", "Software Update", "Settings", "update upgrade macos", "x-apple.systempreferences:com.apple.Software-Update-Settings.extension", ""),
    ("desktop", "Desktop & Dock", "Settings", "dock mission control stage manager hot corners", "x-apple.systempreferences:com.apple.Desktop-Settings.extension", ""),
    ("wallpaper", "Wallpaper", "Settings", "background desktop picture", "x-apple.systempreferences:com.apple.Wallpaper-Settings.extension", ""),
    ("notify", "Notifications", "Settings", "alerts focus", "x-apple.systempreferences:com.apple.Notifications-Settings.extension", ""),
    ("users", "Users & Groups", "Settings", "accounts users password", "x-apple.systempreferences:com.apple.Users-Groups-Settings.extension", ""),
    ("login", "Login Items", "Settings", "startup open at login", "x-apple.systempreferences:com.apple.LoginItems-Settings.extension", ""),
    ("about", "About This Mac", "Settings", "specs chip memory serial", "x-apple.systempreferences:com.apple.SystemProfiler.AboutExtension", ""),
    ("activity", "Activity Monitor", "Tool", "processes task manager cpu memory force quit", "/System/Applications/Utilities/Activity Monitor.app", ""),
    ("terminal", "Terminal", "Tool", "shell command line console", "/System/Applications/Utilities/Terminal.app", ""),
    ("disks", "Disk Utility", "Tool", "drives partitions format", "/System/Applications/Utilities/Disk Utility.app", ""),
    ("sysinfo", "System Information", "Tool", "hardware specs", "/System/Applications/Utilities/System Information.app", ""),
];

/// Where a Windows tool lives: System32, then Windows itself.
#[cfg(windows)]
fn system_file(name: &str) -> String {
    let win = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
    for p in [format!("{win}\\System32\\{name}"), format!("{win}\\{name}")] {
        if std::path::Path::new(&p).exists() {
            return p;
        }
    }
    name.to_string()
}

fn system_items() -> Vec<SysItem> {
    SYSTEM
        .iter()
        .map(|(id, name, kind, keys, target, args)| {
            let link = target.contains(':') && !target.starts_with('/');
            #[cfg(windows)]
            let icon = if link {
                None
            } else if args.starts_with("shell:") && !args.starts_with("shell:::") {
                Some(args.to_string())
            } else {
                Some(system_file(target))
            };
            #[cfg(not(windows))]
            let icon = {
                let _ = args;
                Some(if link { "/System/Applications/System Settings.app".to_string() } else { target.to_string() })
            };
            SysItem { name: name.to_string(), path: format!("sys:{id}"), kind: kind.to_string(), keys: keys.to_string(), icon }
        })
        .collect()
}

fn open_system(id: &str) -> Result<(), String> {
    let Some(&(_, _, _, _, target, args)) = SYSTEM.iter().find(|s| s.0 == id) else { return Err("Unknown.".into()) };
    #[cfg(windows)]
    {
        if target.contains(':') {
            crate::win::open_url(target)
        } else {
            crate::win::launch(&system_file(target), args)
        }
    }
    #[cfg(target_os = "macos")]
    {
        let _ = args;
        if target.starts_with('/') {
            crate::win::launch(target, "")
        } else {
            crate::win::open_url(target)
        }
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = (target, args);
        Err("Cat Start is for Windows.".into())
    }
}

/// Files whose names have the words in them: the ones you opened lately first, then the
/// rest of your folders (as Cat Finder searches them).
fn find_files(q: &str) -> Vec<RecentFile> {
    static RECENT: Mutex<Option<(std::time::Instant, Vec<RecentFile>)>> = Mutex::new(None);
    let term = q.trim().to_lowercase();
    if term.chars().count() < 2 {
        return Vec::new();
    }
    let lately = {
        let mut g = RECENT.lock().unwrap();
        match g.as_ref() {
            Some((at, list)) if at.elapsed() < Duration::from_secs(30) => list.clone(),
            _ => {
                let list = recent(80);
                *g = Some((std::time::Instant::now(), list.clone()));
                list
            }
        }
    };
    let words: Vec<&str> = term.split_whitespace().collect();
    let fits = |name: &str| {
        let n = name.to_lowercase();
        words.iter().all(|w| n.contains(w))
    };
    let mut out: Vec<RecentFile> = lately.into_iter().filter(|f| fits(&f.name)).take(6).collect();
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    for e in crate::finder::search(words.first().copied().unwrap_or(""), "") {
        if out.len() >= 12 {
            break;
        }
        if e.hidden || !fits(&e.name) || out.iter().any(|f| f.path.eq_ignore_ascii_case(&e.path)) {
            continue;
        }
        out.push(RecentFile { name: e.name, path: e.path, ago: now.saturating_sub(e.modified), dir: e.dir });
    }
    out
}

/// For the build's own check: how many apps, how many of them from Windows' own list, one of
/// those by name, and whether its icon could be read.
#[cfg(windows)]
pub fn ci_apps() -> (usize, usize, String, bool) {
    let apps = all_apps();
    let own: Vec<&StartApp> = apps.iter().filter(|a| a.path.starts_with("shell:AppsFolder\\")).collect();
    let icon = own.iter().take(12).any(|a| crate::win::icon_data_url(&a.path).is_some());
    (apps.len(), own.len(), own.first().map(|a| a.name.clone()).unwrap_or_default(), icon)
}

// ------------------------------------------------------------------ commands

#[tauri::command]
pub fn catstart_toggle() {
    toggle();
}

#[tauri::command]
pub fn catstart_hide(app: AppHandle) {
    if let Some(w) = app.get_webview_window("catstart") {
        if w.is_visible().unwrap_or(false) {
            hide_window(&w);
        }
    }
}

#[tauri::command]
pub async fn catstart_info(app: AppHandle) -> StartInfo {
    tauri::async_runtime::spawn_blocking(move || StartInfo { pins: seed_pins(&app), recent: recent(8) }).await.unwrap_or(StartInfo { pins: Vec::new(), recent: Vec::new() })
}

#[tauri::command]
pub async fn catstart_apps(fresh: Option<bool>) -> Vec<StartApp> {
    if fresh.unwrap_or(false) {
        if let Ok(mut g) = APPS.lock() {
            *g = None;
        }
    }
    tauri::async_runtime::spawn_blocking(all_apps).await.unwrap_or_default()
}

/// Open an app, a file or a link, and go away.
#[tauri::command]
pub fn catstart_open(app: AppHandle, path: String) -> Result<(), String> {
    catstart_hide(app.clone());
    if path == "catkey:finder" {
        crate::finder::open(&app, None);
        return Ok(());
    }
    if let Some(id) = path.strip_prefix("sys:") {
        return open_system(id);
    }
    #[cfg(windows)]
    {
        if let Some(id) = path.strip_prefix("shell:AppsFolder\\") {
            return crate::win::launch_app_id(id);
        }
        if path.contains(':') && !path.contains(":\\") {
            return crate::win::open_url(&path);
        }
        crate::win::launch(&path, "")
    }
    #[cfg(target_os = "macos")]
    {
        crate::win::launch(&path, "")
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = path;
        Err("Cat Start is for Windows.".into())
    }
}

/// Look it up on the web (in your browser).
#[tauri::command]
pub fn catstart_web(app: AppHandle, q: String) -> Result<(), String> {
    catstart_hide(app);
    let enc: String = q.trim().bytes().map(|b| match b {
        b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
        b' ' => "+".into(),
        _ => format!("%{b:02X}"),
    }).collect();
    crate::win::open_url(&format!("https://www.google.com/search?q={enc}"))
}

/// Pin an app in Cat Start (or unpin it; or move it to `at`).
#[tauri::command]
pub fn catstart_pin(app: AppHandle, path: String, name: String, pin: bool, at: Option<usize>) {
    if path.is_empty() {
        return;
    }
    let state = app.state::<crate::app::AppState>();
    let mut cfg = state.config.lock().unwrap().clone();
    let pins = &mut cfg.settings.app_dock.start_pins;
    let was = pins.iter().position(|p| p.path.eq_ignore_ascii_case(&path));
    let item = was.map(|i| pins.remove(i)).unwrap_or(DockPin { path, name });
    if pin {
        let i = at.unwrap_or(pins.len()).min(pins.len());
        pins.insert(i, item);
    }
    cfg.settings.app_dock.start_seeded = true;
    if let Ok(cfg) = crate::app::apply_config(&app, cfg) {
        let _ = app.emit("ck://settings", &cfg.settings);
        let _ = app.emit_to("catstart", "ck://catstart-pins", &cfg.settings.app_dock.start_pins);
    }
}

/// Lock, sleep, sign out, restart or shut down.
#[tauri::command]
pub fn catstart_power(app: AppHandle, what: String) -> Result<(), String> {
    catstart_hide(app);
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::System::Shutdown::{ExitWindowsEx, LockWorkStation, EWX_LOGOFF, SHUTDOWN_REASON};
        let shutdown = |args: &str| {
            let win = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
            crate::win::launch(&format!("{win}\\System32\\shutdown.exe"), args)
        };
        match what.as_str() {
            "lock" => {
                LockWorkStation();
                Ok(())
            }
            "sleep" => {
                windows_sys::Win32::System::Power::SetSuspendState(false, false, false);
                Ok(())
            }
            "signout" => {
                ExitWindowsEx(EWX_LOGOFF, 0 as SHUTDOWN_REASON);
                Ok(())
            }
            "restart" => shutdown("/r /t 0"),
            "shutdown" => shutdown("/s /t 0"),
            _ => Err("Unknown.".into()),
        }
    }
    #[cfg(target_os = "macos")]
    {
        mac_power(&what)
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = what;
        Err("Cat Start is for Windows.".into())
    }
}

/// A Mac: lock the screen, sleep, or ask macOS to log out, restart or shut down (it asks you
/// first, with its own little countdown).
#[cfg(target_os = "macos")]
fn mac_power(what: &str) -> Result<(), String> {
    use std::process::{Command, Stdio};
    let run = |cmd: &str, args: &[&str]| -> Result<(), String> {
        Command::new(cmd).args(args).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().map(|_| ()).map_err(|e| e.to_string())
    };
    match what {
        "lock" => {
            // The menu bar's own Lock Screen; failing that, the display sleeps (which locks it).
            let locked = unsafe {
                let lib = libc::dlopen(c"/System/Library/PrivateFrameworks/login.framework/Versions/Current/login".as_ptr(), libc::RTLD_LAZY);
                let f = if lib.is_null() { std::ptr::null_mut() } else { libc::dlsym(lib, c"SACLockScreenImmediate".as_ptr()) };
                if f.is_null() {
                    false
                } else {
                    let lock: extern "C" fn() -> i32 = std::mem::transmute(f);
                    lock();
                    true
                }
            };
            if locked {
                Ok(())
            } else {
                run("/usr/bin/pmset", &["displaysleepnow"])
            }
        }
        "sleep" => run("/usr/bin/pmset", &["sleepnow"]),
        "signout" => run("/usr/bin/osascript", &["-e", "tell application \"loginwindow\" to «event aevtlogo»"]),
        "restart" => run("/usr/bin/osascript", &["-e", "tell application \"loginwindow\" to «event aevtrrst»"]),
        "shutdown" => run("/usr/bin/osascript", &["-e", "tell application \"loginwindow\" to «event aevtrsdn»"]),
        _ => Err("Unknown.".into()),
    }
}

/// Cat Key's own window, on the Cat Taskbar page.
#[tauri::command]
pub fn catstart_settings(app: AppHandle) {
    catstart_hide(app.clone());
    crate::app::show_main(&app);
    let _ = app.emit_to("main", "ck://goto", "appdock");
}

/// Windows' own places Cat Start's search finds (Settings pages, Control Panel, tools).
#[tauri::command]
pub fn catstart_system() -> Vec<SysItem> {
    system_items()
}

/// Your files with these words in their names.
#[tauri::command]
pub async fn catstart_files(q: String) -> Vec<RecentFile> {
    tauri::async_runtime::spawn_blocking(move || find_files(&q)).await.unwrap_or_default()
}

/// Windows' own Start menu, as if the Cat Taskbar weren't there: this once (the Windows key
/// opens Cat Start again right after). With `q`, what you were looking for is typed into it.
#[tauri::command]
pub fn catstart_windows_start(app: AppHandle, q: Option<String>) {
    catstart_hide(app);
    let q = q.unwrap_or_default().trim().chars().take(80).collect::<String>();
    ALLOW_WIN_START.store(now_ms() + if q.is_empty() { 4000 } else { 6000 }, Ordering::SeqCst);
    #[cfg(windows)]
    spawn!(move || {
        std::thread::sleep(Duration::from_millis(160));
        crate::taskbar::peek();
        std::thread::sleep(Duration::from_millis(60));
        // The Windows key, marked as ours: the keyboard hook lets it through to Windows.
        crate::win::tap_key(0x5B, true);
        if !q.is_empty() {
            // Once Windows' Start has the keyboard, type the search into it.
            for _ in 0..30 {
                std::thread::sleep(Duration::from_millis(50));
                let f = crate::win::front_window().to_lowercase();
                if f.contains("start") || f.contains("search") {
                    break;
                }
            }
            std::thread::sleep(Duration::from_millis(250));
            crate::win::type_text(&q);
        }
        crate::log(if q.is_empty() { "cat start: opened Windows' own Start" } else { "cat start: opened Windows' own Start with the search typed in" });
    });
    #[cfg(not(windows))]
    let _ = q;
}
