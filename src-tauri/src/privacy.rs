//! Who's using the microphone, the camera or capturing the screen right now (Windows), for
//! the Cat Island's privacy light. Windows itself keeps this: each app's last start and stop
//! of using them, under the user's privacy settings. A start with no stop means in use.
//! Read every second and a half on a thread of its own; the island hears only of changes.

use serde::Serialize;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter};
use windows_sys::Win32::System::Registry::{RegCloseKey, RegEnumKeyExW, RegGetValueW, RegOpenKeyExW, HKEY, HKEY_CURRENT_USER, KEY_READ, RRF_RT_REG_QWORD};

const BASE: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\CapabilityAccessManager\\ConsentStore";
/// What it is, and its place in the privacy settings.
const KINDS: [(&str, &str); 4] = [("mic", "microphone"), ("camera", "webcam"), ("screen", "graphicsCaptureProgrammatic"), ("screen", "graphicsCaptureWithoutBorder")];

#[derive(Serialize, Clone, PartialEq, Debug)]
#[serde(rename_all = "camelCase")]
pub struct InUse {
    pub kind: String,
    pub app: String,
    /// Since when, in milliseconds since 1970.
    pub since: u64,
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

unsafe fn open(path: &str) -> Option<HKEY> {
    let mut k: HKEY = std::ptr::null_mut();
    (RegOpenKeyExW(HKEY_CURRENT_USER, wide(path).as_ptr(), 0, KEY_READ, &mut k) == 0).then_some(k)
}

unsafe fn subkeys(k: HKEY) -> Vec<String> {
    let mut out = Vec::new();
    for i in 0..400u32 {
        let mut name = [0u16; 512];
        let mut n = name.len() as u32;
        if RegEnumKeyExW(k, i, name.as_mut_ptr(), &mut n, std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut()) != 0 {
            break;
        }
        out.push(String::from_utf16_lossy(&name[..n as usize]));
    }
    out
}

unsafe fn qword(path: &str, name: &str) -> Option<u64> {
    let mut v: u64 = 0;
    let mut size = 8u32;
    (RegGetValueW(HKEY_CURRENT_USER, wide(path).as_ptr(), wide(name).as_ptr(), RRF_RT_REG_QWORD, std::ptr::null_mut(), &mut v as *mut u64 as *mut _, &mut size) == 0).then_some(v)
}

/// A Windows time (100 ns since 1601) as milliseconds since 1970.
fn ms_1970(ft: u64) -> u64 {
    (ft / 10_000).saturating_sub(11_644_473_600_000)
}

/// "Microsoft.ScreenSketch_8wekyb3d8bbwe" → "ScreenSketch"; "C:#Program Files#Zoom#Zoom.exe" → "Zoom".
fn app_name(key: &str, packaged: bool) -> String {
    if packaged {
        let fam = key.split('_').next().unwrap_or(key);
        let last = fam.rsplit('.').next().unwrap_or(fam);
        match last {
            "ScreenSketch" => "Snipping Tool".into(),
            "WindowsCamera" => "Camera".into(),
            "WindowsSoundRecorder" => "Sound Recorder".into(),
            _ => last.to_string(),
        }
    } else {
        let file = key.rsplit('#').next().unwrap_or(key);
        let stem = file.strip_suffix(".exe").or_else(|| file.strip_suffix(".EXE")).unwrap_or(file);
        let mut c = stem.chars();
        c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
    }
}

/// Everything in use right now.
pub fn now() -> Vec<InUse> {
    let me = std::env::current_exe().ok().and_then(|p| p.file_name().map(|f| f.to_string_lossy().to_lowercase())).unwrap_or_default();
    let mut out: Vec<InUse> = Vec::new();
    unsafe {
        for (kind, cap) in KINDS {
            let root = format!("{BASE}\\{cap}");
            let Some(k) = open(&root) else { continue };
            let mut places: Vec<(String, bool)> = subkeys(k).into_iter().filter(|s| s != "NonPackaged").map(|s| (format!("{root}\\{s}"), true)).collect();
            RegCloseKey(k);
            if let Some(np) = open(&format!("{root}\\NonPackaged")) {
                places.extend(subkeys(np).into_iter().map(|s| (format!("{root}\\NonPackaged\\{s}"), false)));
                RegCloseKey(np);
            }
            for (path, packaged) in places {
                let (Some(start), Some(stop)) = (qword(&path, "LastUsedTimeStart"), qword(&path, "LastUsedTimeStop")) else { continue };
                if start == 0 || stop != 0 {
                    continue;
                }
                let key = path.rsplit('\\').next().unwrap_or_default();
                if !packaged && !me.is_empty() && key.to_lowercase().ends_with(&me) {
                    continue;
                }
                let item = InUse { kind: kind.into(), app: app_name(key, packaged), since: ms_1970(start) };
                if !out.iter().any(|o| o.kind == item.kind && o.app == item.app) {
                    out.push(item);
                }
            }
        }
    }
    out.sort_by_key(|a| a.since);
    out
}

/// Watch, and tell the island when something starts or stops.
pub fn start(app: &AppHandle) {
    let app = app.clone();
    std::thread::Builder::new()
        .name("catkey-privacy".into())
        .spawn(move || {
            let mut last: Vec<InUse> = Vec::new();
            loop {
                let got = now();
                if got != last {
                    for g in got.iter().filter(|g| !last.iter().any(|l| l.kind == g.kind && l.app == g.app)) {
                        crate::log(&format!("privacy: {} {} in use", g.app, match g.kind.as_str() { "mic" => "has the microphone", "camera" => "has the camera", _ => "is capturing the screen" }));
                    }
                    let _ = app.emit_to("island", "ck://privacy", &got);
                    last = got;
                }
                let _ = SystemTime::now().duration_since(UNIX_EPOCH);
                std::thread::sleep(Duration::from_millis(1500));
            }
        })
        .ok();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names() {
        assert_eq!(app_name("Microsoft.ScreenSketch_8wekyb3d8bbwe", true), "Snipping Tool");
        assert_eq!(app_name("C:#Program Files#Zoom#bin#zoom.exe", false), "Zoom");
    }
}
