//! The permissions Cat Key works with, each with a light: on, off, or "asks when needed".
//! The essential ones (a Mac's Accessibility and Input Monitoring: the keyboard) make Cat Key
//! work at all; the rest are for one part each (the screen for CatGPT, the microphone for
//! recordings, your folders for Cat Finder). When an essential one is off, the island says so
//! and the app shows it on every page. On a Mac, "Allow" opens the right page of System
//! Settings with a small guide beside it: drag Cat Key into the list.

use serde::Serialize;
use std::time::Duration;
use tauri::{AppHandle, Emitter};

#[derive(Serialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Perm {
    pub id: &'static str,
    pub name: &'static str,
    /// What it's for, in a line.
    pub what: &'static str,
    /// Cat Key doesn't work without it.
    pub essential: bool,
    /// "on", "off" or "ask" (macOS asks the first time it's needed).
    pub state: &'static str,
    /// It can be taken back from here (macOS forgets Cat Key's switch).
    pub can_revoke: bool,
}

#[cfg(target_os = "macos")]
mod mac {
    use std::ffi::c_void;

    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        pub fn CGPreflightListenEventAccess() -> bool;
        pub fn CGPreflightPostEventAccess() -> bool;
        pub fn CGRequestListenEventAccess() -> bool;
    }
    #[link(name = "AVFoundation", kind = "framework")]
    extern "C" {}

    /// The microphone's state for Cat Key: 0 not asked yet, 1 restricted, 2 denied, 3 allowed.
    pub fn mic_status() -> i64 {
        use objc2::runtime::AnyClass;
        use objc2::msg_send;
        use objc2_foundation::NSString;
        let Some(cls) = AnyClass::get(c"AVCaptureDevice") else { return 0 };
        let audio = NSString::from_str("soun");
        unsafe { msg_send![cls, authorizationStatusForMediaType: &*audio] }
    }

    /// Ask for the microphone the way macOS wants it asked: its own box comes up, and Cat Key
    /// lands in the Microphone list (it isn't there until it has asked once).
    pub fn ask_mic() {
        use objc2::runtime::{AnyClass, Bool};
        use objc2::msg_send;
        use objc2_foundation::NSString;
        let Some(cls) = AnyClass::get(c"AVCaptureDevice") else { return };
        let audio = NSString::from_str("soun");
        let done = block2::RcBlock::new(|_granted: Bool| {});
        unsafe {
            let _: () = msg_send![cls, requestAccessForMediaType: &*audio, completionHandler: &*done];
        }
    }

    /// Full Disk Access: only an app that has it can open the privacy database's file.
    pub fn full_disk() -> bool {
        let home = std::env::var("HOME").unwrap_or_default();
        std::fs::File::open(format!("{home}/Library/Application Support/com.apple.TCC/TCC.db")).is_ok()
            || std::fs::read_dir(format!("{home}/Library/Safari")).is_ok()
    }

    /// After asking: if macOS's own box came up, bring it to the front (and leave System
    /// Settings shut: the box has its own button for that). True when it did.
    pub fn prompt_in_front(wait_ms: u64) -> bool {
        crate::mac_switch::prompt_to_front(wait_ms)
    }

    #[allow(dead_code)]
    pub fn _keep(_: *const c_void) {}
}

/// Every permission, with its light.
pub fn list() -> Vec<Perm> {
    #[cfg(target_os = "macos")]
    {
        let ax = crate::win::keyboard_allowed();
        let listen = unsafe { mac::CGPreflightListenEventAccess() };
        let post = unsafe { mac::CGPreflightPostEventAccess() };
        let mic = mac::mic_status();
        vec![
            Perm { id: "accessibility", name: "Accessibility", what: "Your shortcuts and remapped keys work in every app, and Cat Key can move and switch windows.", essential: true, state: if ax && post { "on" } else { "off" }, can_revoke: true },
            Perm { id: "input", name: "Input Monitoring", what: "With Accessibility, some Macs want this too before Cat Key hears every key you press. Allow it if a shortcut doesn't fire.", essential: false, state: if listen { "on" } else { "off" }, can_revoke: true },
            Perm { id: "screen", name: "Screen & System Audio Recording", what: "CatGPT's screenshots and recordings, and window names in the app switcher.", essential: false, state: if crate::cg::can_record() { "on" } else { "off" }, can_revoke: true },
            Perm { id: "mic", name: "Microphone", what: "Your voice in a recording, only when you switch that on.", essential: false, state: match mic { 3 => "on", 0 => "ask", _ => "off" }, can_revoke: true },
            Perm { id: "files", name: "Full Disk Access", what: "Optional. Without it, macOS asks once for each protected place (Desktop, Documents, Downloads, other disks) the first time Cat Finder opens it. With it, Cat Finder never asks.", essential: false, state: if mac::full_disk() { "on" } else { "ask" }, can_revoke: false },
        ]
    }
    #[cfg(windows)]
    {
        vec![
            Perm { id: "admin", name: "Run as administrator", what: "Your shortcuts reach apps that run as administrator too (Task Manager, admin terminals, some games).", essential: false, state: if crate::win::is_elevated() { "on" } else { "off" }, can_revoke: false },
            Perm { id: "mic", name: "Microphone for desktop apps", what: "Your voice in a recording, only when you switch that on.", essential: false, state: if crate::cg::mic_privacy_blocked().is_some() { "off" } else { "on" }, can_revoke: false },
        ]
    }
    // Linux: the keyboard through the system's input devices (a rule lets the person signed in use
    // them, the way keyboard tools on Linux do), and a text reader for Copy text.
    #[cfg(target_os = "linux")]
    {
        vec![
            Perm { id: "keyboard", name: "Keyboard access", what: "The Super key for Cat Spot, your shortcuts and remapped keys, in every app. Allow asks for your password once and adds a small rule that lets you, while you're signed in, use the keyboard through Cat Key.", essential: true, state: if crate::win::keyboard_allowed() { "on" } else { "off" }, can_revoke: false },
            Perm { id: "reader", name: "Text reader", what: "Copy text reads the words in a part of your screen with Tesseract, the free text reader. Allow installs it with your system's own installer (it asks for your password).", essential: false, state: if crate::cg::reader_present() { "on" } else { "off" }, can_revoke: false },
        ]
    }
    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    Vec::new()
}

#[tauri::command]
pub fn permissions_list() -> Vec<Perm> {
    list()
}

/// Mac: is this copy signed with Cat Key's certificate (then macOS keeps its permissions
/// through updates), or ad hoc (each version looks new to macOS)? Always true elsewhere.
#[tauri::command]
pub fn permissions_kept() -> bool {
    #[cfg(target_os = "macos")]
    {
        let Ok(exe) = std::env::current_exe() else { return false };
        // …/Cat Key.app/Contents/MacOS/CatKey → the app
        let Some(app) = exe.ancestors().nth(3) else { return false };
        match std::process::Command::new("/usr/bin/codesign").arg("-dv").arg(app).stdin(std::process::Stdio::null()).output() {
            Ok(o) => {
                let info = String::from_utf8_lossy(&o.stderr);
                o.status.success() && !info.contains("Signature=adhoc") && info.contains("Authority=")
            }
            Err(_) => false,
        }
    }
    #[cfg(not(target_os = "macos"))]
    true
}

/// Let one in: macOS's own prompt where there is one, the right page of System Settings, and
/// (for the lists you add apps to) the guide that shows how to drag Cat Key in.
#[tauri::command]
pub fn permission_allow(app: AppHandle, id: String) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        // macOS's own question comes first; System Settings (with the guide beside it) only
        // when no question came up, so nothing covers the question.
        let app2 = app.clone();
        let which = id.clone();
        spawn!(move || {
            let (page, list, asked): (&str, &'static str, bool) = match which.as_str() {
                "accessibility" => {
                    let asked = if crate::win::keyboard_allowed() {
                        false
                    } else {
                        crate::win::reset_permissions(&["Accessibility", "ListenEvent", "PostEvent"]);
                        let _ = crate::hook::ask_permission();
                        true
                    };
                    ("Privacy_Accessibility", "Accessibility", asked)
                }
                "input" => {
                    crate::win::reset_permissions(&["ListenEvent"]);
                    unsafe { mac::CGRequestListenEventAccess() };
                    ("Privacy_ListenEvent", "Input Monitoring", true)
                }
                "screen" => {
                    let asked = !crate::cg::can_record();
                    if asked {
                        crate::win::reset_permissions(&["ScreenCapture"]);
                        let _ = crate::cg::ask_to_record();
                    }
                    ("Privacy_ScreenCapture", "Screen & System Audio Recording", asked)
                }
                "mic" => {
                    // Asking puts Cat Key in the list (macOS only lists apps that asked).
                    if mac::mic_status() != 3 {
                        crate::win::reset_permissions(&["Microphone"]);
                        mac::ask_mic();
                    }
                    ("Privacy_Microphone", "", true)
                }
                // Full Disk Access has a + and takes a dragged app.
                "files" => ("Privacy_AllFiles", "Full Disk Access", false),
                _ => return,
            };
            if asked && mac::prompt_in_front(1600) {
                // The question is up and in front. The guide waits under it for the list.
                if !list.is_empty() {
                    crate::permit::guide(&app2, list);
                }
                return;
            }
            let _ = crate::win::open_url(&format!("x-apple.systempreferences:com.apple.preference.security?{page}"));
            if !list.is_empty() {
                crate::permit::guide(&app2, list);
            }
        });
        if !matches!(id.as_str(), "accessibility" | "input" | "screen" | "mic" | "files") {
            return Err("unknown permission".into());
        }
        Ok(())
    }
    #[cfg(windows)]
    {
        let _ = app;
        match id.as_str() {
            "mic" => crate::win::open_url("ms-settings:privacy-microphone"),
            _ => Err("That one is switched in Cat Key's General settings.".into()),
        }
    }
    #[cfg(target_os = "linux")]
    {
        spawn!(move || {
            match id.as_str() {
                "keyboard" => {
                    crate::hook::ask_permission();
                }
                "reader" => {
                    crate::cg::install_reader();
                }
                _ => {}
            }
            let _ = app.emit("ck://perms", &list());
        });
        Ok(())
    }
    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    {
        let _ = (app, id);
        Ok(())
    }
}

/// Take one back: macOS forgets Cat Key's switch (it asks again next time).
#[tauri::command]
pub fn permission_revoke(id: String) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        let service: &[&str] = match id.as_str() {
            "accessibility" => &["Accessibility", "PostEvent"],
            "input" => &["ListenEvent"],
            "screen" => &["ScreenCapture"],
            "mic" => &["Microphone"],
            "files" => &["SystemPolicyAllFiles", "SystemPolicyDesktopFolder", "SystemPolicyDocumentsFolder", "SystemPolicyDownloadsFolder"],
            _ => return Err("unknown permission".into()),
        };
        crate::win::reset_permissions(service);
        Ok(())
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = id;
        Err("Windows keeps that one in its own settings.".into())
    }
}

/// Keep an eye on the essential ones: when one goes off, the island says so (and again every
/// half hour while it stays off), and the app's pages show it.
pub fn watch(app: AppHandle) {
    std::thread::Builder::new()
        .name("catkey-perms".into())
        .spawn(move || {
            std::thread::sleep(Duration::from_secs(8));
            let mut last: Vec<Perm> = Vec::new();
            let mut told = std::time::Instant::now() - Duration::from_secs(3600);
            loop {
                let now = list();
                let missing: Vec<&Perm> = now.iter().filter(|p| p.essential && p.state != "on").collect();
                if now != last {
                    let _ = app.emit("ck://perms", &now);
                    // One just came on: the guide beside System Settings has done its job.
                    if now.iter().any(|p| p.state == "on" && last.iter().any(|o| o.id == p.id && o.state != "on")) {
                        crate::permit::guide_close(app.clone());
                    }
                }
                if !missing.is_empty() && (now != last || told.elapsed() > Duration::from_secs(1800)) {
                    let names: Vec<&str> = missing.iter().map(|p| p.name).collect();
                    crate::island::notice("warn", &format!("Cat Key needs {}: open Cat Key → Permissions", names.join(" and ")));
                    told = std::time::Instant::now();
                }
                last = now;
                std::thread::sleep(Duration::from_secs(20));
            }
        })
        .ok();
}
