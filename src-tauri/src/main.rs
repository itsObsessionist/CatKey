#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Cat Key: a purr-fect keyboard shortcut remapper for Windows, macOS and Linux.
//!
//! The system-specific parts have the same module names on both systems, so the rest of
//! the app reads the same: `win` (system helpers), `hook` (the keyboard engine's eyes and
//! hands), `coach` and `purr`. On a Mac they come from the `mac*` files.

/// A thread named after where it starts (file:line), so the usage log can say which one is busy.
macro_rules! spawn {
    ($f:expr) => {
        std::thread::Builder::new().name(concat!(file!(), ":", line!()).into()).spawn($f).expect("failed to spawn thread")
    };
}

mod app;
mod catgpt;
mod commands;
mod dock;
mod keysound;
mod purr;
mod ambience;
mod appdock;
mod systray;
mod taskbar;
mod catstart;
mod finder;
mod term;
mod control;
mod ctl_lists;
mod notify;
mod drift;
mod islandweb;
mod widgets;
mod wallpaper;
mod updater;
#[cfg(windows)]
mod dock_drop;
#[cfg(windows)]
mod drop_catch;
#[cfg(target_os = "macos")]
mod mac_paws;
#[cfg(windows)]
mod paw_cursor;
#[cfg(windows)]
mod cursors;
mod mcp;
mod shape;
mod paws;
mod permit;
mod perms;
#[cfg(windows)]
mod nap;
mod switcher;
mod spotkeys;
#[cfg(windows)]
mod demo;
mod fresh;
mod glass;
mod ocr;
#[cfg(windows)]
mod usage;
#[cfg(windows)]
mod alttab;
#[cfg(windows)]
mod trackpad;
#[cfg(windows)]
mod privacy;
mod island;
mod media;
mod tray;
mod vitals;
#[cfg(target_os = "macos")]
mod mac_switch;
#[cfg(target_os = "macos")]
mod mac_win;
#[cfg(target_os = "macos")]
mod mac_meta;

#[cfg(windows)]
mod coach;
#[cfg(windows)]
mod hook;
#[cfg(windows)]
mod win;
#[cfg(windows)]
#[path = "cg_win.rs"]
mod cg;

#[cfg(target_os = "macos")]
#[path = "mac_coach.rs"]
mod coach;
#[cfg(target_os = "macos")]
#[path = "mac_hook.rs"]
mod hook;
#[cfg(target_os = "macos")]
#[path = "macos.rs"]
mod win;
#[cfg(target_os = "macos")]
#[path = "cg_mac.rs"]
mod cg;

// Linux (P-151): the same names again, from the linux* files.
#[cfg(target_os = "linux")]
#[path = "linux_coach.rs"]
mod coach;
#[cfg(target_os = "linux")]
#[path = "linux_hook.rs"]
mod hook;
#[cfg(target_os = "linux")]
#[path = "linux.rs"]
mod win;
#[cfg(target_os = "linux")]
#[path = "cg_linux.rs"]
mod cg;

use std::io::Write;

/// Append a line to catkey.log in the data folder (kept small).
/// WebView2's settings, the same for every window (WebView2 needs them identical across one
/// app; macOS and Linux ignore them): wry's own defaults, and at most four page processes.
/// Each window used to get a page process of its own (eight to eleven of them, about 70 MB
/// each, all day); now Cat Key's pages share four. Pages from elsewhere (the island's web
/// page) still get their own.
pub const WEB_ARGS: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --renderer-process-limit=4";

/// One line at a time: the line is made first and written in one go, one thread after
/// another, so two threads' lines no longer run into each other.
static LOG_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

pub fn log(msg: &str) {
    let line = format!("[{}] {}\n", win::local_clock(), msg);
    let _one = LOG_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let path = app::config_dir().join("catkey.log");
    if std::fs::metadata(&path).map(|m| m.len() > 256 * 1024).unwrap_or(false) {
        let _ = std::fs::remove_file(&path);
    }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
        let _ = f.write_all(line.as_bytes());
    }
}

fn main() {
    // If anything goes badly wrong, say what in catkey.log, so a window that never opens can be explained.
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let at = info.location().map(|l| format!(" at {}:{}", l.file(), l.line())).unwrap_or_default();
        let what = info
            .payload()
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| info.payload().downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "unknown problem".into());
        let thread = std::thread::current().name().unwrap_or("unnamed").to_string();
        log(&format!("crashed on thread {thread}{at}: {what}"));
        // Never leave someone without a taskbar.
        taskbar::restore_if_replacing();
        #[cfg(windows)]
        trackpad::quitting();
        default_hook(info);
    }));
    let args: Vec<String> = std::env::args().collect();
    // Started by an AI app (Claude Desktop…) as its Cat Key connection: speak MCP and nothing else.
    if args.iter().any(|a| a == "--mcp") {
        mcp::serve();
        return;
    }
    // For checking: write the apps "Your apps" would list to a file, and quit.
    if let Some(i) = args.iter().position(|a| a == "--list-apps") {
        let apps = win::installed_apps();
        let text = serde_json::to_string_pretty(&apps).unwrap_or_default();
        match args.get(i + 1) {
            Some(file) => {
                let _ = std::fs::write(file, text);
            }
            None => println!("{text}"),
        }
        return;
    }
    // For the Mac checks: what Cat Finder asks about each file in a folder, then quit.
    // (Run inside the app once it's up: see "--finder-check" in app.rs.)
    log(&format!("start {} ({})", env!("CARGO_PKG_VERSION"), std::env::consts::OS));
    // Linux on Wayland: Cat Key's own windows (the island, the Cat Taskbar, Cat Spot) need to sit
    // where they belong and stay on top, which Wayland doesn't let an app ask for; through
    // XWayland they can. And WebKit's newer way of drawing leaves some graphics cards blank.
    #[cfg(target_os = "linux")]
    {
        if std::env::var_os("WAYLAND_DISPLAY").is_some() && std::env::var_os("DISPLAY").is_some() && std::env::var_os("GDK_BACKEND").is_none() {
            std::env::set_var("GDK_BACKEND", "x11");
            log("linux: a Wayland desktop; Cat Key's windows go through XWayland so they can sit in place");
        }
        if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
            std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
        }
    }
    // After a relaunch (for example into admin mode), wait for the old copy to exit.
    if let Some(i) = args.iter().position(|a| a == "--wait-pid") {
        if let Some(pid) = args.get(i + 1).and_then(|p| p.parse::<u32>().ok()) {
            win::wait_for_pid(pid, 15_000);
        }
    }
    // Started as administrator by the "when opened" task: the copy that started it left a
    // note (which copy to wait for, and whether you opened Cat Key yourself).
    let mut args = args;
    if args.iter().any(|a| a == "--from-task") {
        let note = app::config_dir().join("handoff.json");
        let v: serde_json::Value = std::fs::read(&note).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        let _ = std::fs::remove_file(&note);
        if let Some(pid) = v.get("pid").and_then(|p| p.as_u64()) {
            win::wait_for_pid(pid as u32, 15_000);
        }
        if !v.get("show").and_then(|s| s.as_bool()).unwrap_or(true) {
            args.push("--hidden".into());
        }
    }
    app::run(args);
}
