//! The trackpad (Windows): three fingers sliding sideways drive Cat Key's Alt+Tab row.
//!
//! Windows hands any program the trackpad's own reports (raw input, the precision touchpad's
//! HID reports): where each finger is. Cat Key reads them on a thread of its own and turns
//! them into the row's steps (the gesture itself is in catkey_core::swipe). Windows' own
//! three-finger swipe would open Windows' switcher at the same time, so while this is on it
//! steps aside (its setting is put back as it was when this is turned off or Cat Key quits),
//! and three fingers up or down do what Windows' swipe did: every window, the desktop.

use catkey_core::swipe::{Swipe, SwipeOut};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use windows_sys::Win32::Devices::HumanInterfaceDevice::{
    HidP_GetCaps, HidP_GetUsageValue, HidP_GetUsages, HidP_GetValueCaps, HidP_Input, HIDP_CAPS, HIDP_VALUE_CAPS, PHIDP_PREPARSED_DATA,
};
use windows_sys::Win32::Foundation::HANDLE;
use windows_sys::Win32::UI::Input::{
    GetRawInputData, GetRawInputDeviceInfoW, RegisterRawInputDevices, HRAWINPUT, RAWINPUTDEVICE, RAWINPUTHEADER, RIDEV_INPUTSINK, RIDI_PREPARSEDDATA,
    RID_INPUT, RIM_TYPEHID,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{CreateWindowExW, GetMessageW, HWND_MESSAGE, MSG, WM_INPUT};

static ON: AtomicBool = AtomicBool::new(false);
static STARTED: AtomicBool = AtomicBool::new(false);
static SEEN: AtomicBool = AtomicBool::new(false);

const KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\PrecisionTouchPad";
const MINE: &str = "Software\\CatKey";
const VALUE: &str = "ThreeFingerSlideEnabled";
const SAVED: &str = "ThreeFingerSlideWas";

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

fn reg_get(key: &str, name: &str) -> Option<u32> {
    use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};
    let (k, n) = (wide(key), wide(name));
    let mut v: u32 = 0;
    let mut size = 4u32;
    let r = unsafe { RegGetValueW(HKEY_CURRENT_USER, k.as_ptr(), n.as_ptr(), RRF_RT_REG_DWORD, std::ptr::null_mut(), &mut v as *mut u32 as *mut _, &mut size) };
    (r == 0).then_some(v)
}

fn reg_set(key: &str, name: &str, v: Option<u32>) -> bool {
    use windows_sys::Win32::System::Registry::{RegDeleteKeyValueW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_DWORD};
    let (k, n) = (wide(key), wide(name));
    unsafe {
        match v {
            Some(v) => RegSetKeyValueW(HKEY_CURRENT_USER, k.as_ptr(), n.as_ptr(), REG_DWORD, &v as *const u32 as *const _, 4) == 0,
            None => RegDeleteKeyValueW(HKEY_CURRENT_USER, k.as_ptr(), n.as_ptr()) == 0,
        }
    }
}

/// Tell Windows the touchpad's settings changed (the touchpad service reads them again).
fn settings_changed() {
    use windows_sys::Win32::UI::WindowsAndMessaging::{SendMessageTimeoutW, HWND_BROADCAST, SMTO_ABORTIFHUNG, WM_SETTINGCHANGE};
    let what = wide("PrecisionTouchPad");
    let mut r = 0usize;
    unsafe { SendMessageTimeoutW(HWND_BROADCAST, WM_SETTINGCHANGE, 0, what.as_ptr() as isize, SMTO_ABORTIFHUNG, 300, &mut r) };
}

/// Windows' own three-finger swipe: set aside (remembering what it was) or put back.
fn windows_swipe(aside: bool) {
    let saved = reg_get(MINE, SAVED);
    if aside {
        // Only the default ("switch apps and show desktop", or never set) is taken over: a
        // swipe set to change desktops or the volume is the user's choice, and stays.
        let now = reg_get(KEY, VALUE).unwrap_or(1);
        if saved.is_none() && now == 1 {
            reg_set(MINE, SAVED, Some(now));
            reg_set(KEY, VALUE, Some(0));
            settings_changed();
            crate::log("trackpad: Windows' own three-finger swipe set aside while Cat Key's row has it");
        } else if saved.is_none() {
            crate::log(&format!("trackpad: Windows' three-finger swipe is set to something else ({now}); left as it is"));
        }
    } else if let Some(was) = saved {
        reg_set(KEY, VALUE, Some(was));
        reg_set(MINE, SAVED, None);
        settings_changed();
        crate::log("trackpad: Windows' own three-finger swipe is back");
    }
}

/// Is the row driven by the trackpad now (Windows' own swipe aside)?
fn ours() -> bool {
    reg_get(MINE, SAVED).is_some()
}

/// Turned on or off (or at start-up).
pub fn set_on(on: bool) {
    let was = ON.swap(on, Ordering::SeqCst);
    windows_swipe(on);
    if on && !STARTED.swap(true, Ordering::SeqCst) {
        std::thread::Builder::new().name("catkey-trackpad".into()).spawn(listen).ok();
    }
    if was != on {
        crate::log(if on { "trackpad: three-finger swipes drive Cat Key's row" } else { "trackpad: three-finger swipes are Windows' again" });
    }
}

/// Cat Key is quitting (or updating). Windows' own swipe stays set aside: Windows reads that
/// setting only when you sign in, so giving it back on every quit undid it before the next
/// sign-in ever saw it, and Windows' big switcher kept coming up over Cat Key's row. Turning
/// the swipe off in Cat Key's Alt+Tab settings gives it back.
pub fn quitting() {
    if ON.load(Ordering::SeqCst) && ours() {
        crate::log("trackpad: quitting; Windows' own three-finger swipe stays set aside (turn the swipe off in Cat Key to give it back)");
    }
}

/// A finger's part of the report (its link collection), with its X and Y ranges.
type Finger = (u16, (i32, i32), (i32, i32));

/// What a trackpad is, read once: its fingers' places in its reports.
struct Pad {
    pre: Vec<u8>,
    /// Each finger's part of the report (its link collection), with its X and Y ranges.
    fingers: Vec<Finger>,
    report_len: u32,
}

fn pad_of(dev: HANDLE) -> Option<Pad> {
    unsafe {
        let mut size = 0u32;
        GetRawInputDeviceInfoW(dev, RIDI_PREPARSEDDATA, std::ptr::null_mut(), &mut size);
        if size == 0 || size > 1 << 20 {
            return None;
        }
        let mut pre = vec![0u8; size as usize];
        if GetRawInputDeviceInfoW(dev, RIDI_PREPARSEDDATA, pre.as_mut_ptr() as *mut _, &mut size) as i32 <= 0 {
            return None;
        }
        let pp = pre.as_ptr() as PHIDP_PREPARSED_DATA;
        let mut caps: HIDP_CAPS = std::mem::zeroed();
        if HidP_GetCaps(pp, &mut caps) != 0x0011_0000 {
            return None;
        }
        let mut n = caps.NumberInputValueCaps;
        let mut vc: Vec<HIDP_VALUE_CAPS> = vec![std::mem::zeroed(); n as usize];
        if HidP_GetValueCaps(HidP_Input, vc.as_mut_ptr(), &mut n, pp) != 0x0011_0000 {
            return None;
        }
        vc.truncate(n as usize);
        type Ranges = ((i32, i32), (i32, i32));
        let mut by: HashMap<u16, Ranges> = HashMap::new();
        let mut order: Vec<u16> = Vec::new();
        for c in &vc {
            if c.UsagePage != 0x01 {
                continue;
            }
            let usage = if c.IsRange { c.Anonymous.Range.UsageMin } else { c.Anonymous.NotRange.Usage };
            let range = (c.LogicalMin, c.LogicalMax.max(c.LogicalMin + 1));
            let e = by.entry(c.LinkCollection).or_insert(((0, 1), (0, 1)));
            if !order.contains(&c.LinkCollection) {
                order.push(c.LinkCollection);
            }
            match usage {
                0x30 => e.0 = range,
                0x31 => e.1 = range,
                _ => {}
            }
        }
        let fingers: Vec<_> = order.into_iter().map(|lc| (lc, by[&lc].0, by[&lc].1)).collect();
        (!fingers.is_empty()).then_some(Pad { pre, fingers, report_len: caps.InputReportByteLength as u32 })
    }
}

/// The fingers in one report: (contact id, on the pad, x 0–1, y 0–1); and the contact count
/// the report gives (0 when it continues the one before).
fn read(pad: &Pad, report: &[u8]) -> (u32, Vec<(u32, bool, f32, f32)>) {
    let pp = pad.pre.as_ptr() as PHIDP_PREPARSED_DATA;
    let mut out = Vec::new();
    let mut count = 0u32;
    unsafe {
        let len = report.len() as u32;
        let rp = report.as_ptr();
        HidP_GetUsageValue(HidP_Input, 0x0D, 0, 0x54, &mut count, pp, rp, len);
        for &(lc, (x0, x1), (y0, y1)) in &pad.fingers {
            let (mut x, mut y, mut id) = (0u32, 0u32, 0u32);
            if HidP_GetUsageValue(HidP_Input, 0x01, lc, 0x30, &mut x, pp, rp, len) != 0x0011_0000 {
                continue;
            }
            HidP_GetUsageValue(HidP_Input, 0x01, lc, 0x31, &mut y, pp, rp, len);
            HidP_GetUsageValue(HidP_Input, 0x0D, lc, 0x51, &mut id, pp, rp, len);
            let mut usages = [0u16; 16];
            let mut n = usages.len() as u32;
            let tip = HidP_GetUsages(HidP_Input, 0x0D, lc, usages.as_mut_ptr(), &mut n, pp, rp as *mut u8, len) == 0x0011_0000
                && usages[..n as usize].contains(&0x42);
            let fx = (x as i32 - x0) as f32 / (x1 - x0) as f32;
            let fy = (y as i32 - y0) as f32 / (y1 - y0) as f32;
            out.push((id, tip, fx.clamp(0.0, 1.0), fy.clamp(0.0, 1.0)));
        }
    }
    (count, out)
}

fn listen() {
    unsafe {
        let class = wide("Static");
        let hwnd = CreateWindowExW(0, class.as_ptr(), std::ptr::null(), 0, 0, 0, 0, 0, HWND_MESSAGE, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null());
        if hwnd.is_null() {
            crate::log("trackpad: couldn't listen (no window)");
            return;
        }
        let rid = RAWINPUTDEVICE { usUsagePage: 0x0D, usUsage: 0x05, dwFlags: RIDEV_INPUTSINK, hwndTarget: hwnd };
        if RegisterRawInputDevices(&rid, 1, std::mem::size_of::<RAWINPUTDEVICE>() as u32) == 0 {
            crate::log("trackpad: Windows didn't let Cat Key read the trackpad");
            return;
        }
        let mut pads: HashMap<usize, Option<Pad>> = HashMap::new();
        // Each finger as last seen: on the pad?, where, when.
        let mut fingers: HashMap<u32, (bool, f32, f32, Instant)> = HashMap::new();
        let mut swipe = Swipe::default();
        let mut pending: usize = 0;
        let mut most = 0usize;
        let mut buf: Vec<u8> = Vec::new();
        let mut m: MSG = std::mem::zeroed();
        while GetMessageW(&mut m, std::ptr::null_mut(), 0, 0) > 0 {
            if m.message != WM_INPUT || !ON.load(Ordering::Relaxed) {
                continue;
            }
            let h = m.lParam as HRAWINPUT;
            let hs = std::mem::size_of::<RAWINPUTHEADER>() as u32;
            let mut size = 0u32;
            GetRawInputData(h, RID_INPUT, std::ptr::null_mut(), &mut size, hs);
            if size == 0 {
                continue;
            }
            buf.resize(size as usize, 0);
            if GetRawInputData(h, RID_INPUT, buf.as_mut_ptr() as *mut _, &mut size, hs) != size {
                continue;
            }
            let head = &*(buf.as_ptr() as *const RAWINPUTHEADER);
            if head.dwType != RIM_TYPEHID {
                continue;
            }
            let pad = pads.entry(head.hDevice as usize).or_insert_with(|| pad_of(head.hDevice));
            let Some(pad) = pad.as_ref() else { continue };
            if !SEEN.swap(true, Ordering::SeqCst) {
                crate::log(&format!("trackpad: reading the trackpad ({} fingers at most)", pad.fingers.len()));
            }
            // RAWHID: its report size, how many reports, then the reports.
            let at = hs as usize;
            let each = u32::from_ne_bytes(buf[at..at + 4].try_into().unwrap_or([0; 4])) as usize;
            let many = u32::from_ne_bytes(buf[at + 4..at + 8].try_into().unwrap_or([0; 4])) as usize;
            let data = &buf[at + 8..];
            let now = Instant::now();
            for i in 0..many {
                let Some(r) = data.get(i * each..(i + 1) * each) else { break };
                let r = if (pad.report_len as usize) < r.len() && pad.report_len > 0 { &r[..pad.report_len as usize] } else { r };
                let (count, got) = read(pad, r);
                // A trackpad with room for fewer fingers than are down sends one touch in several
                // reports: the first says how many fingers there are, the rest say 0 and carry
                // on. Only that many slots are real; the others are leftovers, and reading them
                // would lift a finger that's still down.
                if count > 0 {
                    pending = count as usize;
                }
                let take = pending.min(got.len());
                pending -= take;
                for &(id, tip, x, y) in got.iter().take(take) {
                    fingers.insert(id, (tip, x, y, now));
                }
            }
            fingers.retain(|_, f| f.0 && now.duration_since(f.3) < Duration::from_millis(90));
            let down: Vec<(f32, f32)> = fingers.values().map(|f| (f.1, f.2)).collect();
            if down.len() > most {
                most = down.len();
                if most >= 3 {
                    crate::log(&format!("trackpad: {most} fingers down"));
                }
            }
            for o in swipe.feed(&down) {
                act(o);
            }
        }
    }
}

fn act(o: SwipeOut) {
    match o {
        SwipeOut::Begin(d) => {
            crate::alttab::pad(Some(d));
            // If Windows' own swipe is still on (Windows reads the setting only at sign-in on
            // some PCs), its switcher comes up too: say so, once.
            std::thread::spawn(|| {
                std::thread::sleep(Duration::from_millis(300));
                let f = crate::win::front_window().to_lowercase();
                static SAID: AtomicBool = AtomicBool::new(false);
                if (f.contains("task switching") || f.contains("xamlexplorerhostislandwindow")) && !SAID.swap(true, Ordering::SeqCst) {
                    crate::log("trackpad: Windows' own switcher came up too: Windows hasn't taken the new swipe setting yet (sign out and in once)");
                    crate::island::notice("warn", "Sign out of Windows once, and three-finger swipes are Cat Key's alone");
                }
            });
        }
        SwipeOut::Step(d) => crate::alttab::pad(Some(d)),
        SwipeOut::End => crate::alttab::pad(None),
        // What Windows' own swipe did, while it's aside.
        SwipeOut::Up if ours() => crate::win::send_combo(&[0x5B], 0x09),
        SwipeOut::Down if ours() => crate::win::send_combo(&[0x5B], 0x44),
        _ => {}
    }
}
