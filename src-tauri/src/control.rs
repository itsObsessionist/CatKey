//! The Cat Island's control centre: the computer's volume (and mute), the screen's
//! brightness (where the screen lets an app set it), and Wi-Fi and Bluetooth on or off.

use serde::Serialize;

#[derive(Serialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct Controls {
    /// 0–100, or None when it can't be read.
    pub volume: Option<u32>,
    pub muted: bool,
    /// 0–100, or None when this screen doesn't let apps set it.
    pub brightness: Option<u32>,
    /// On or off, or None when there isn't one (or it can't be told).
    pub wifi: Option<bool>,
    pub bluetooth: Option<bool>,
    /// The microphone in use: 0–100, and whether it's muted.
    pub mic: Option<u32>,
    pub mic_muted: bool,
    /// Where the sound plays, and which microphone listens (their names).
    pub output: Option<String>,
    pub input: Option<String>,
    /// The Wi-Fi network you're on, when the system says.
    pub wifi_name: Option<String>,
}

// ------------------------------------------------------------------ volume

#[cfg(windows)]
fn endpoint() -> Option<windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume> {
    use windows::Win32::Media::Audio::{eMultimedia, eRender, IMMDeviceEnumerator, MMDeviceEnumerator};
    use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED};
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let en: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
        let dev = en.GetDefaultAudioEndpoint(eRender, eMultimedia).ok()?;
        dev.Activate(CLSCTX_ALL, None).ok()
    }
}

pub fn volume(set: Option<u32>, mute: Option<bool>) -> (Option<u32>, bool) {
    #[cfg(windows)]
    unsafe {
        let Some(ep) = endpoint() else { return (None, false) };
        if let Some(v) = set {
            let _ = ep.SetMasterVolumeLevelScalar((v.min(100) as f32) / 100.0, std::ptr::null());
            if v > 0 {
                let _ = ep.SetMute(false, std::ptr::null());
            }
        }
        if let Some(m) = mute {
            let _ = ep.SetMute(m, std::ptr::null());
        }
        let v = ep.GetMasterVolumeLevelScalar().ok().map(|f| (f * 100.0).round() as u32);
        let m = ep.GetMute().map(|b| b.as_bool()).unwrap_or(false);
        (v, m)
    }
    #[cfg(target_os = "macos")]
    {
        let osa = |s: &str| std::process::Command::new("osascript").arg("-e").arg(s).output().ok().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string());
        if let Some(v) = set {
            osa(&format!("set volume output volume {}", v.min(100)));
        }
        if let Some(m) = mute {
            osa(&format!("set volume output muted {m}"));
        }
        let v = osa("output volume of (get volume settings)").and_then(|s| s.parse().ok());
        let m = osa("output muted of (get volume settings)").map(|s| s == "true").unwrap_or(false);
        (v, m)
    }
    // Linux: the sound server's own tool (PipeWire's and PulseAudio's both answer to pactl).
    #[cfg(target_os = "linux")]
    {
        let pactl = |a: &[&str]| std::process::Command::new("pactl").args(a).output().ok().map(|o| String::from_utf8_lossy(&o.stdout).to_string());
        if let Some(v) = set {
            pactl(&["set-sink-volume", "@DEFAULT_SINK@", &format!("{}%", v.min(100))]);
        }
        if let Some(m) = mute {
            pactl(&["set-sink-mute", "@DEFAULT_SINK@", if m { "1" } else { "0" }]);
        }
        let v = pactl(&["get-sink-volume", "@DEFAULT_SINK@"]).and_then(|s| s.split('/').nth(1).and_then(|p| p.trim().trim_end_matches('%').trim().parse().ok()));
        let m = pactl(&["get-sink-mute", "@DEFAULT_SINK@"]).map(|s| s.contains("yes")).unwrap_or(false);
        (v, m)
    }
}

// ------------------------------------------------------------------ brightness

/// A laptop's own screen (the "LCD" device), the way Windows' older brightness keys did it.
#[cfg(windows)]
unsafe fn lcd(set: Option<u32>) -> Option<u32> {
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::Storage::FileSystem::{CreateFileW, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING};
    use windows_sys::Win32::System::IO::DeviceIoControl;
    const QUERY_SUPPORTED: u32 = 0x0023_0494;
    const QUERY: u32 = 0x0023_0498;
    const SET: u32 = 0x0023_049C;
    let path = crate::win::wide("\\\\.\\LCD");
    let h = CreateFileW(path.as_ptr(), 0xC000_0000, FILE_SHARE_READ | FILE_SHARE_WRITE, std::ptr::null(), OPEN_EXISTING, 0, std::ptr::null_mut());
    if h == INVALID_HANDLE_VALUE {
        return None;
    }
    let mut levels = [0u8; 256];
    let mut got = 0u32;
    let ok = DeviceIoControl(h, QUERY_SUPPORTED, std::ptr::null(), 0, levels.as_mut_ptr() as _, 256, &mut got, std::ptr::null_mut()) != 0 && got > 0;
    let mut out = None;
    if ok {
        let levels = &levels[..got as usize];
        if let Some(v) = set {
            // The closest level the screen supports.
            let want = v.min(100) as i32;
            let lv = *levels.iter().min_by_key(|l| (**l as i32 - want).abs()).unwrap_or(&100);
            let mut db = [3u8, lv, lv];
            let mut n = 0u32;
            DeviceIoControl(h, SET, db.as_mut_ptr() as _, 3, std::ptr::null_mut(), 0, &mut n, std::ptr::null_mut());
        }
        let mut db = [0u8; 3];
        let mut n = 0u32;
        if DeviceIoControl(h, QUERY, std::ptr::null(), 0, db.as_mut_ptr() as _, 3, &mut n, std::ptr::null_mut()) != 0 {
            out = Some(db[1].max(db[2]) as u32);
        }
    }
    CloseHandle(h);
    out
}

/// An external screen over DDC/CI (most monitors allow it).
#[cfg(windows)]
unsafe fn ddc(set: Option<u32>) -> Option<u32> {
    use windows_sys::Win32::Devices::Display::{
        DestroyPhysicalMonitors, GetMonitorBrightness, GetNumberOfPhysicalMonitorsFromHMONITOR, GetPhysicalMonitorsFromHMONITOR, SetMonitorBrightness,
        PHYSICAL_MONITOR,
    };
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::Graphics::Gdi::{MonitorFromPoint, MONITOR_DEFAULTTOPRIMARY};
    let mon = MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY);
    let mut n = 0u32;
    if GetNumberOfPhysicalMonitorsFromHMONITOR(mon, &mut n) == 0 || n == 0 {
        return None;
    }
    let mut pms: Vec<PHYSICAL_MONITOR> = vec![std::mem::zeroed(); n as usize];
    if GetPhysicalMonitorsFromHMONITOR(mon, n, pms.as_mut_ptr()) == 0 {
        return None;
    }
    let mut out = None;
    for pm in &pms {
        let (mut lo, mut cur, mut hi) = (0u32, 0u32, 0u32);
        if GetMonitorBrightness(pm.hPhysicalMonitor, &mut lo, &mut cur, &mut hi) == 0 || hi <= lo {
            continue;
        }
        if let Some(v) = set {
            let target = lo + (hi - lo) * v.min(100) / 100;
            SetMonitorBrightness(pm.hPhysicalMonitor, target);
            cur = target;
        }
        out = Some((cur - lo) * 100 / (hi - lo));
        break;
    }
    DestroyPhysicalMonitors(n, pms.as_ptr());
    out
}

pub fn brightness(set: Option<u32>) -> Option<u32> {
    #[cfg(windows)]
    unsafe {
        lcd(set).or_else(|| ddc(set))
    }
    #[cfg(not(windows))]
    {
        let _ = set;
        None
    }
}

// ------------------------------------------------------------------ Wi-Fi and Bluetooth

/// "wifi" or "bluetooth": on or off now (after setting it, when `set` is given).
pub fn radio(kind: &str, set: Option<bool>) -> Option<bool> {
    #[cfg(windows)]
    {
        use windows::Devices::Radios::{Radio, RadioKind, RadioState};
        let want = if kind == "bluetooth" { RadioKind::Bluetooth } else { RadioKind::WiFi };
        let radios = Radio::GetRadiosAsync().ok()?.join().ok()?;
        let n = radios.Size().ok()?;
        for i in 0..n {
            let Ok(r) = radios.GetAt(i) else { continue };
            if r.Kind().ok()? != want {
                continue;
            }
            if let Some(on) = set {
                let _ = Radio::RequestAccessAsync().ok().and_then(|a| a.join().ok());
                let _ = r.SetStateAsync(if on { RadioState::On } else { RadioState::Off }).ok().and_then(|a| a.join().ok());
            }
            return Some(r.State().ok()? == RadioState::On);
        }
        None
    }
    #[cfg(not(windows))]
    {
        if kind == "wifi" {
            return crate::ctl_lists::mac_wifi(set);
        }
        let _ = set;
        None
    }
}

pub fn all() -> Controls {
    // Each one on its own, with a time limit: a screen that doesn't answer (DDC/CI) or radios
    // that never reply mustn't hold up the rest (or the island's control centre).
    let vol = within(1500, || volume(None, None));
    let bright = within(1500, || brightness(None));
    let wifi = within(1500, || radio("wifi", None));
    let bt = within(1500, || radio("bluetooth", None));
    let mic = within(1500, || crate::ctl_lists::mic(None, None));
    let outs = within(1500, || crate::ctl_lists::audio(false));
    let ins = within(1500, || crate::ctl_lists::audio(true));
    let wifi = wifi.flatten();
    let wifi_name = if wifi == Some(true) { within(1500, crate::ctl_lists::wifi_name).flatten() } else { None };
    let (volume, muted) = vol.unwrap_or((None, false));
    let (mic, mic_muted) = mic.unwrap_or((None, false));
    let now = |l: Option<Vec<crate::ctl_lists::AudioDev>>| l.and_then(|l| l.into_iter().find(|d| d.on)).map(|d| d.name);
    Controls { volume, muted, brightness: bright.flatten(), wifi, bluetooth: bt.flatten(), mic, mic_muted, output: now(outs), input: now(ins), wifi_name }
}

/// Run `f` on its own thread; its answer if it comes within `ms` (otherwise None, and it's
/// left to finish by itself).
fn within<T: Send + 'static>(ms: u64, f: impl FnOnce() -> T + Send + 'static) -> Option<T> {
    let (tx, rx) = std::sync::mpsc::channel();
    spawn!(move || {
        let _ = tx.send(f());
    });
    rx.recv_timeout(std::time::Duration::from_millis(ms)).ok()
}

// ------------------------------------------------------------------ commands

#[tauri::command]
pub async fn control_state() -> Controls {
    tauri::async_runtime::spawn_blocking(all).await.unwrap_or_default()
}

/// Change one thing: "volume" (0–100), "mute" (true/false), "brightness" (0–100), "wifi"
/// or "bluetooth" (true/false). Answers how everything is after.
#[tauri::command]
pub async fn control_set(what: String, value: serde_json::Value) -> Controls {
    tauri::async_runtime::spawn_blocking(move || {
        match what.as_str() {
            "volume" => {
                volume(value.as_u64().map(|v| v as u32), None);
            }
            "mute" => {
                volume(None, value.as_bool());
            }
            "brightness" => {
                brightness(value.as_u64().map(|v| v as u32));
            }
            "wifi" | "bluetooth" => {
                radio(&what, value.as_bool());
            }
            "mic" => {
                crate::ctl_lists::mic(value.as_u64().map(|v| v as u32), None);
            }
            "micmute" => {
                crate::ctl_lists::mic(None, value.as_bool());
            }
            _ => {}
        }
        all()
    })
    .await
    .unwrap_or_default()
}

/// Windows' own pages for what the control centre can't switch itself.
#[tauri::command]
pub fn control_open(what: String) -> Result<(), String> {
    #[cfg(windows)]
    {
        let url = match what.as_str() {
            "night" => "ms-settings:nightlight",
            "focus" => "ms-settings:quiethours",
            "display" => "ms-settings:display",
            "sound" => "ms-settings:sound",
            "wifi" => "ms-settings:network-wifi",
            "bluetooth" => "ms-settings:bluetooth",
            "battery" => "ms-settings:batterysaver",
            "mic" => "ms-settings:sound",
            "networks" => "ms-availablenetworks:",
            _ => return Err("Unknown.".into()),
        };
        crate::win::open_url(url)
    }
    #[cfg(target_os = "macos")]
    {
        let url = match what.as_str() {
            "night" | "display" => "x-apple.systempreferences:com.apple.Displays-Settings.extension",
            "focus" => "x-apple.systempreferences:com.apple.Focus-Settings.extension",
            "sound" => "x-apple.systempreferences:com.apple.Sound-Settings.extension",
            "wifi" => "x-apple.systempreferences:com.apple.wifi-settings-extension",
            "bluetooth" => "x-apple.systempreferences:com.apple.BluetoothSettings",
            _ => "x-apple.systempreferences:",
        };
        std::process::Command::new("open").arg(url).spawn().map(|_| ()).map_err(|e| e.to_string())
    }
    // Linux: the desktop's own settings (GNOME's panels by name; elsewhere its settings app).
    #[cfg(target_os = "linux")]
    {
        let panel = match what.as_str() {
            "night" | "display" => "display",
            "sound" => "sound",
            "wifi" => "wifi",
            "bluetooth" => "bluetooth",
            _ => "",
        };
        let mut c = std::process::Command::new("gnome-control-center");
        if !panel.is_empty() {
            c.arg(panel);
        }
        c.spawn().map(|_| ()).or_else(|_| std::process::Command::new("systemsettings").spawn().map(|_| ())).map_err(|e| e.to_string())
    }
}
