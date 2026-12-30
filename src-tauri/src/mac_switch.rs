//! The app switcher on a Mac: where the pointer is, the screen under it, the apps with
//! windows (front to back, like the Mac's own ⌘Tab) and bringing one to the front.
//! Everything here is in points, with the origin at the top left of the main screen.

use crate::switcher::{Screen, SwitchItem};
use catkey_core::switcher::Rect;
use core_foundation::base::TCFType;
use core_foundation::string::CFString;
use objc2::rc::autoreleasepool;
use objc2_app_kit::{NSApplicationActivationOptions, NSApplicationActivationPolicy, NSRunningApplication, NSWorkspace};
use std::collections::HashMap;
use std::ffi::c_void;
use std::process::{Command, Stdio};
use std::ptr::null;
use std::time::{Duration, Instant};

type CFTypeRef = *const c_void;

#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
struct CGPoint {
    x: f64,
    y: f64,
}

#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
struct CGSize {
    width: f64,
    height: f64,
}

#[repr(C)]
#[derive(Clone, Copy, Default, Debug)]
struct CGRect {
    origin: CGPoint,
    size: CGSize,
}

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGEventCreate(source: CFTypeRef) -> CFTypeRef;
    fn CGEventGetLocation(event: CFTypeRef) -> CGPoint;
    fn CGGetDisplaysWithPoint(point: CGPoint, max: u32, displays: *mut u32, count: *mut u32) -> i32;
    fn CGDisplayBounds(display: u32) -> CGRect;
    fn CGWindowListCopyWindowInfo(option: u32, relative_to: u32) -> CFTypeRef;
    fn CGRectMakeWithDictionaryRepresentation(dict: CFTypeRef, rect: *mut CGRect) -> bool;
    static kCGWindowLayer: CFTypeRef;
    static kCGWindowOwnerPID: CFTypeRef;
    static kCGWindowName: CFTypeRef;
    static kCGWindowBounds: CFTypeRef;
    static kCGWindowAlpha: CFTypeRef;
    static kCGWindowOwnerName: CFTypeRef;
}

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    fn CFRelease(cf: CFTypeRef);
    fn CFArrayGetCount(array: CFTypeRef) -> isize;
    fn CFArrayGetValueAtIndex(array: CFTypeRef, index: isize) -> CFTypeRef;
    fn CFDictionaryGetValue(dict: CFTypeRef, key: CFTypeRef) -> CFTypeRef;
    fn CFNumberGetValue(number: CFTypeRef, kind: isize, out: *mut c_void) -> bool;
    fn CFGetTypeID(cf: CFTypeRef) -> usize;
    fn CFStringGetTypeID() -> usize;
    fn CFNumberGetTypeID() -> usize;
}

#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    fn AXIsProcessTrusted() -> bool;
    fn AXUIElementCreateApplication(pid: i32) -> CFTypeRef;
    fn AXUIElementCopyAttributeValue(element: CFTypeRef, attribute: CFTypeRef, value: *mut CFTypeRef) -> i32;
    fn AXUIElementSetMessagingTimeout(element: CFTypeRef, seconds: f32) -> i32;
}

const ON_SCREEN_ONLY: u32 = 1 << 0;
const EXCLUDE_DESKTOP: u32 = 1 << 4;
const CF_SINT64: isize = 4;
const CF_FLOAT64: isize = 6;

/// Where a mouse event happened (for the mouse tap).
pub(crate) fn event_location(event: *mut c_void) -> (f64, f64) {
    if event.is_null() {
        return (0.0, 0.0);
    }
    let p = unsafe { CGEventGetLocation(event as CFTypeRef) };
    (p.x, p.y)
}

/// Where the pointer is.
pub fn pointer() -> Option<(f64, f64)> {
    unsafe {
        let ev = CGEventCreate(null());
        if ev.is_null() {
            return None;
        }
        let p = CGEventGetLocation(ev);
        CFRelease(ev);
        Some((p.x, p.y))
    }
}

/// The screen under a point. The part free of the menu bar and the Dock comes from the
/// window side when the panel opens; here it's the whole screen.
pub fn screen_at(x: f64, y: f64) -> Option<Screen> {
    unsafe {
        let mut id = 0u32;
        let mut n = 0u32;
        if CGGetDisplaysWithPoint(CGPoint { x, y }, 1, &mut id, &mut n) != 0 || n == 0 {
            return None;
        }
        let b = CGDisplayBounds(id);
        let full = Rect::new(b.origin.x, b.origin.y, b.size.width, b.size.height);
        Some(Screen { full, work: full, scale: 1.0 })
    }
}

unsafe fn number(dict: CFTypeRef, key: CFTypeRef) -> Option<i64> {
    let v = CFDictionaryGetValue(dict, key);
    if v.is_null() || CFGetTypeID(v) != CFNumberGetTypeID() {
        return None;
    }
    let mut out: i64 = 0;
    CFNumberGetValue(v, CF_SINT64, &mut out as *mut i64 as *mut c_void).then_some(out)
}

unsafe fn float(dict: CFTypeRef, key: CFTypeRef) -> Option<f64> {
    let v = CFDictionaryGetValue(dict, key);
    if v.is_null() || CFGetTypeID(v) != CFNumberGetTypeID() {
        return None;
    }
    let mut out: f64 = 0.0;
    CFNumberGetValue(v, CF_FLOAT64, &mut out as *mut f64 as *mut c_void).then_some(out)
}

unsafe fn string(dict: CFTypeRef, key: CFTypeRef) -> Option<String> {
    let v = CFDictionaryGetValue(dict, key);
    if v.is_null() || CFGetTypeID(v) != CFStringGetTypeID() {
        return None;
    }
    Some(CFString::wrap_under_get_rule(v as _).to_string())
}

/// The title of an app's front window, asked through Accessibility (only when Cat Key
/// has it, which the keyboard needs anyway). Quick: an app that's busy gets 0.15 s.
fn front_window_title(pid: i32) -> Option<String> {
    unsafe {
        if !AXIsProcessTrusted() {
            return None;
        }
        let app = AXUIElementCreateApplication(pid);
        if app.is_null() {
            return None;
        }
        AXUIElementSetMessagingTimeout(app, 0.15);
        let focused = CFString::from_static_string("AXFocusedWindow");
        let title_key = CFString::from_static_string("AXTitle");
        let mut out = None;
        let mut win: CFTypeRef = null();
        if AXUIElementCopyAttributeValue(app, focused.as_concrete_TypeRef() as CFTypeRef, &mut win) == 0 && !win.is_null() {
            let mut t: CFTypeRef = null();
            if AXUIElementCopyAttributeValue(win, title_key.as_concrete_TypeRef() as CFTypeRef, &mut t) == 0 && !t.is_null() {
                if CFGetTypeID(t) == CFStringGetTypeID() {
                    out = Some(CFString::wrap_under_create_rule(t as _).to_string());
                } else {
                    CFRelease(t);
                }
            }
            CFRelease(win);
        }
        CFRelease(app);
        out.filter(|s| !s.trim().is_empty())
    }
}

/// The apps you can switch to: the ones with windows on screen first, front to back,
/// then the ones that are hidden or have no window open.
pub fn switch_windows() -> Vec<SwitchItem> {
    let own = std::process::id() as i32;
    let mut order: Vec<i32> = Vec::new();
    let mut names: HashMap<i32, String> = HashMap::new();
    unsafe {
        let list = CGWindowListCopyWindowInfo(ON_SCREEN_ONLY | EXCLUDE_DESKTOP, 0);
        if !list.is_null() {
            for i in 0..CFArrayGetCount(list) {
                let d = CFArrayGetValueAtIndex(list, i);
                if d.is_null() || number(d, kCGWindowLayer).unwrap_or(1) != 0 {
                    continue;
                }
                let Some(pid) = number(d, kCGWindowOwnerPID).map(|p| p as i32) else { continue };
                if pid == own || float(d, kCGWindowAlpha).unwrap_or(1.0) <= 0.01 {
                    continue;
                }
                let mut r = CGRect::default();
                let b = CFDictionaryGetValue(d, kCGWindowBounds);
                if b.is_null() || !CGRectMakeWithDictionaryRepresentation(b, &mut r) || r.size.width < 40.0 || r.size.height < 40.0 {
                    continue;
                }
                if !order.contains(&pid) {
                    order.push(pid);
                    // Window names only come with Screen Recording; often there's none.
                    if let Some(t) = string(d, kCGWindowName).filter(|t| !t.trim().is_empty()) {
                        names.insert(pid, t);
                    }
                }
            }
            CFRelease(list);
        }
    }
    let started = Instant::now();
    autoreleasepool(|_| {
        let ws = NSWorkspace::sharedWorkspace();
        let front = ws.frontmostApplication().map(|a| a.processIdentifier());
        let mut apps: Vec<(usize, SwitchItem)> = Vec::new();
        for app in ws.runningApplications().iter() {
            if app.activationPolicy() != NSApplicationActivationPolicy::Regular {
                continue;
            }
            let pid = app.processIdentifier();
            if pid == own || app.isTerminated() {
                continue;
            }
            let bundle = app.bundleIdentifier().map(|s| s.to_string()).unwrap_or_default();
            let name = app.localizedName().map(|s| s.to_string()).unwrap_or_else(|| bundle.clone());
            let path = app.bundleURL().and_then(|u| u.path()).map(|p| p.to_string()).unwrap_or_default();
            let rank = order.iter().position(|p| *p == pid);
            let mut title = names.get(&pid).cloned().unwrap_or_default();
            if title.is_empty() && rank.is_some() && started.elapsed() < Duration::from_millis(250) {
                title = front_window_title(pid).unwrap_or_default();
            }
            apps.push((
                rank.unwrap_or(usize::MAX),
                SwitchItem {
                    id: pid.to_string(),
                    title,
                    app: name,
                    exe: bundle.to_lowercase(),
                    path,
                    front: Some(pid) == front,
                    min: rank.is_none() || app.isHidden(),
                    can_close: true,
                    pinned: false,
                    closed: false,
                    own: String::new(),
                    own_id: String::new(),
                },
            ));
        }
        apps.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.app.to_lowercase().cmp(&b.1.app.to_lowercase())));
        apps.into_iter().map(|(_, it)| it).collect()
    })
}

/// The app whose window is at a point (front to back), for the coach. `None` when it's
/// the menu bar or the desktop.
pub fn pid_at(x: f64, y: f64) -> Option<i32> {
    unsafe {
        let list = CGWindowListCopyWindowInfo(ON_SCREEN_ONLY | EXCLUDE_DESKTOP, 0);
        if list.is_null() {
            return None;
        }
        let mut found = None;
        for i in 0..CFArrayGetCount(list) {
            let d = CFArrayGetValueAtIndex(list, i);
            if d.is_null() || float(d, kCGWindowAlpha).unwrap_or(1.0) <= 0.01 {
                continue;
            }
            // The menu bar and the Dock (layers 20 and up, below pop-up menus) aren't an app's.
            let layer = number(d, kCGWindowLayer).unwrap_or(0);
            if (20..100).contains(&layer) {
                continue;
            }
            let mut r = CGRect::default();
            let b = CFDictionaryGetValue(d, kCGWindowBounds);
            if b.is_null() || !CGRectMakeWithDictionaryRepresentation(b, &mut r) {
                continue;
            }
            if x >= r.origin.x && x < r.origin.x + r.size.width && y >= r.origin.y && y < r.origin.y + r.size.height {
                found = number(d, kCGWindowOwnerPID).map(|p| p as i32);
                break;
            }
        }
        CFRelease(list);
        found
    }
}

fn open_app(path: &str) -> bool {
    !path.is_empty()
        && Command::new("/usr/bin/open")
            .arg("-a")
            .arg(path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
}

/// Bring an app to the front. `reopen`: it has no window on screen, so ask it the way the
/// Dock does (which brings back a minimised window, or opens a new one).
pub fn switch_to(id: &str, reopen: bool) -> bool {
    if id.starts_with("catkey:") {
        return crate::switcher::own_switch(id, false);
    }
    let Ok(pid) = id.parse::<i32>() else { return false };
    let path = autoreleasepool(|_| {
        let app = NSRunningApplication::runningApplicationWithProcessIdentifier(pid)?;
        let path = app.bundleURL().and_then(|u| u.path()).map(|p| p.to_string()).unwrap_or_default();
        if !reopen {
            if app.isHidden() {
                app.unhide();
            }
            #[allow(deprecated)]
            app.activateWithOptions(NSApplicationActivationOptions::ActivateAllWindows | NSApplicationActivationOptions::ActivateIgnoringOtherApps);
        }
        Some(path)
    });
    let Some(path) = path else { return false };
    if reopen {
        return open_app(&path);
    }
    // Newer macOS can turn an app's request down; then the Dock's way always works.
    std::thread::sleep(Duration::from_millis(150));
    if crate::win::front_app().map(|(_, p)| p) != Some(pid) {
        return open_app(&path);
    }
    true
}

/// On a Mac the switcher lists apps, so closing one means quitting it (it can still ask
/// to save first).
pub fn switch_close(id: &str) -> bool {
    if id.starts_with("catkey:") {
        return crate::switcher::own_switch(id, true);
    }
    let Ok(pid) = id.parse::<i32>() else { return false };
    autoreleasepool(|_| NSRunningApplication::runningApplicationWithProcessIdentifier(pid).map(|a| a.terminate()).unwrap_or(false))
}

/// Apps always have their bundle's icon on a Mac.
pub fn window_icon(_id: &str) -> Option<String> {
    None
}

// ------------------------------------------------------------------ the Cat Dock

/// An app with a Dock icon (one per app on a Mac), as the Cat Dock lists it.
#[derive(Clone, Debug)]
pub struct RunApp {
    pub pid: i32,
    pub name: String,
    pub path: String,
    pub hidden: bool,
}

/// The apps with a Dock icon right now, Cat Key's own left out. Cheap (no windows looked at).
pub fn running() -> Vec<RunApp> {
    let own = std::process::id() as i32;
    autoreleasepool(|_| {
        let ws = NSWorkspace::sharedWorkspace();
        let mut out = Vec::new();
        for app in ws.runningApplications().iter() {
            if app.activationPolicy() != NSApplicationActivationPolicy::Regular || app.isTerminated() {
                continue;
            }
            let pid = app.processIdentifier();
            if pid == own {
                continue;
            }
            let bundle = app.bundleIdentifier().map(|s| s.to_string()).unwrap_or_default();
            let name = app.localizedName().map(|s| s.to_string()).unwrap_or_else(|| bundle.clone());
            let path = app.bundleURL().and_then(|u| u.path()).map(|p| p.to_string()).unwrap_or_default();
            out.push(RunApp { pid, name, path, hidden: app.isHidden() });
        }
        out
    })
}

static LAST_FRONT: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);
static OWN_SINCE: std::sync::Mutex<Option<Instant>> = std::sync::Mutex::new(None);

/// Keep track of the app in front (a few times a second, from the Cat Dock's watch): a click
/// on the Cat Dock brings Cat Key itself forward for a moment, and the dock still has to know
/// which app you were in.
pub fn note_front() {
    let own = std::process::id() as i32;
    let Some((_, pid)) = crate::win::front_app() else { return };
    let mut since = OWN_SINCE.lock().unwrap_or_else(|e| e.into_inner());
    if pid == own {
        since.get_or_insert_with(Instant::now);
    } else {
        *since = None;
        LAST_FRONT.store(pid, std::sync::atomic::Ordering::SeqCst);
    }
}

/// The app you're in: the one in front, or, while Cat Key is only in front because the Cat
/// Dock was just clicked, the one before it. None while you're using Cat Key's own window.
pub fn front_pid() -> Option<i32> {
    let own = std::process::id() as i32;
    let (_, pid) = crate::win::front_app()?;
    if pid != own {
        return Some(pid);
    }
    let since = *OWN_SINCE.lock().unwrap_or_else(|e| e.into_inner());
    let just_now = since.map(|t| t.elapsed() < Duration::from_millis(1500)).unwrap_or(true);
    let last = LAST_FRONT.load(std::sync::atomic::Ordering::SeqCst);
    (just_now && last != 0).then_some(last)
}

/// Hide an app (like ⌘H).
pub fn hide_app(pid: i32) -> bool {
    autoreleasepool(|_| NSRunningApplication::runningApplicationWithProcessIdentifier(pid).map(|a| a.hide()).unwrap_or(false))
}

/// The windows on screen (normal ones, not too small) of one app, or of every app (pid 0):
/// (pid, x, y, w, h) in points from the top left of the main screen, front to back.
pub fn windows_on_screen(only: i32) -> Vec<(i32, f64, f64, f64, f64)> {
    let own = std::process::id() as i32;
    let mut out = Vec::new();
    unsafe {
        let list = CGWindowListCopyWindowInfo(ON_SCREEN_ONLY | EXCLUDE_DESKTOP, 0);
        if list.is_null() {
            return out;
        }
        for i in 0..CFArrayGetCount(list) {
            let d = CFArrayGetValueAtIndex(list, i);
            if d.is_null() || number(d, kCGWindowLayer).unwrap_or(1) != 0 {
                continue;
            }
            let Some(pid) = number(d, kCGWindowOwnerPID).map(|p| p as i32) else { continue };
            if pid == own || (only != 0 && pid != only) || float(d, kCGWindowAlpha).unwrap_or(1.0) <= 0.01 {
                continue;
            }
            let mut r = CGRect::default();
            let b = CFDictionaryGetValue(d, kCGWindowBounds);
            if b.is_null() || !CGRectMakeWithDictionaryRepresentation(b, &mut r) || r.size.width < 40.0 || r.size.height < 40.0 {
                continue;
            }
            out.push((pid, r.origin.x, r.origin.y, r.size.width, r.size.height));
        }
        CFRelease(list);
    }
    out
}

/// Does the app you're in have a window over this spot (x, y, w, h in points)?
pub fn front_covers(x: f64, y: f64, w: f64, h: f64) -> bool {
    let Some(pid) = front_pid() else { return false };
    windows_on_screen(pid).iter().any(|&(_, wx, wy, ww, wh)| wx < x + w && wx + ww > x && wy < y + h && wy + wh > y)
}

/// Does the app you're in fill the main screen (full screen, or zoomed to all of it)?
pub fn front_fills_screen() -> bool {
    let Some(pid) = front_pid() else { return false };
    let Some(s) = screen_at(1.0, 1.0) else { return false };
    let (sw, sh) = (s.full.w, s.full.h);
    windows_on_screen(pid).iter().any(|&(_, wx, wy, ww, wh)| wx <= s.full.x + 2.0 && wy <= s.full.y + 40.0 && ww >= sw - 4.0 && wh >= sh - 44.0)
}

/// Show the desktop: every app hides; again, and the ones that hid come back. `own_showing`:
/// Cat Key has a window of its own out; `own_hidden`: it put some away last time. True when
/// this hid things (Cat Key's own go too), false when it brought them back.
pub fn show_desktop(own_showing: bool, own_hidden: bool) -> bool {
    static HID: std::sync::Mutex<Vec<i32>> = std::sync::Mutex::new(Vec::new());
    let mut hid = HID.lock().unwrap_or_else(|e| e.into_inner());
    let visible: Vec<i32> = running().into_iter().filter(|a| !a.hidden).map(|a| a.pid).collect();
    let with_windows: Vec<i32> = {
        let on = windows_on_screen(0);
        visible.into_iter().filter(|p| on.iter().any(|w| w.0 == *p)).collect()
    };
    if with_windows.is_empty() && !own_showing && (!hid.is_empty() || own_hidden) {
        autoreleasepool(|_| {
            for pid in hid.drain(..) {
                if let Some(a) = NSRunningApplication::runningApplicationWithProcessIdentifier(pid) {
                    a.unhide();
                }
            }
        });
        return false;
    }
    for pid in &with_windows {
        hide_app(*pid);
    }
    *hid = with_windows;
    true
}

// ------------------------------------------------------------------ room for the Cat Dock

#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    fn AXUIElementSetAttributeValue(element: CFTypeRef, attribute: CFTypeRef, value: CFTypeRef) -> i32;
    fn AXValueCreate(kind: u32, value: *const c_void) -> CFTypeRef;
    fn AXValueGetValue(value: CFTypeRef, kind: u32, out: *mut c_void) -> bool;
}

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGEventSourceButtonState(state: i32, button: u32) -> bool;
}

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    static kCFBooleanTrue: CFTypeRef;
}

const AX_POINT: u32 = 1;
const AX_SIZE: u32 = 2;

unsafe fn ax_get(el: CFTypeRef, name: &'static str) -> CFTypeRef {
    let key = CFString::from_static_string(name);
    let mut v: CFTypeRef = null();
    if AXUIElementCopyAttributeValue(el, key.as_concrete_TypeRef() as CFTypeRef, &mut v) != 0 {
        return null();
    }
    v
}

unsafe fn ax_true(el: CFTypeRef, name: &'static str) -> bool {
    let v = ax_get(el, name);
    if v.is_null() {
        return false;
    }
    let yes = v == kCFBooleanTrue;
    CFRelease(v);
    yes
}

unsafe fn ax_string(el: CFTypeRef, name: &'static str) -> Option<String> {
    let v = ax_get(el, name);
    if v.is_null() {
        return None;
    }
    if CFGetTypeID(v) != CFStringGetTypeID() {
        CFRelease(v);
        return None;
    }
    Some(CFString::wrap_under_create_rule(v as _).to_string())
}

/// A window's frame through Accessibility: x, y, w, h in points from the top left of the main screen.
unsafe fn ax_frame(win: CFTypeRef) -> Option<(f64, f64, f64, f64)> {
    let (p, s) = (ax_get(win, "AXPosition"), ax_get(win, "AXSize"));
    let mut at = CGPoint::default();
    let mut size = CGSize::default();
    let ok = !p.is_null() && !s.is_null() && AXValueGetValue(p, AX_POINT, &mut at as *mut CGPoint as *mut c_void) && AXValueGetValue(s, AX_SIZE, &mut size as *mut CGSize as *mut c_void);
    for v in [p, s] {
        if !v.is_null() {
            CFRelease(v);
        }
    }
    ok.then_some((at.x, at.y, size.width, size.height))
}

unsafe fn ax_set_frame(win: CFTypeRef, x: f64, y: f64, w: f64, h: f64) {
    let at = CGPoint { x, y };
    let size = CGSize { width: w, height: h };
    let pv = AXValueCreate(AX_POINT, &at as *const CGPoint as *const c_void);
    let sv = AXValueCreate(AX_SIZE, &size as *const CGSize as *const c_void);
    let pk = CFString::from_static_string("AXPosition");
    let sk = CFString::from_static_string("AXSize");
    // Moved first, then sized (a window can't grow past the screen from where it is).
    if !pv.is_null() {
        AXUIElementSetAttributeValue(win, pk.as_concrete_TypeRef() as CFTypeRef, pv);
        CFRelease(pv);
    }
    if !sv.is_null() {
        AXUIElementSetAttributeValue(win, sk.as_concrete_TypeRef() as CFTypeRef, sv);
        CFRelease(sv);
    }
}

/// Is the app you're in showing a window in macOS's own full screen (its own Space)?
pub fn front_in_full_screen() -> bool {
    let Some(pid) = front_pid() else { return false };
    unsafe {
        if !AXIsProcessTrusted() {
            return front_fills_screen();
        }
        let app = AXUIElementCreateApplication(pid);
        if app.is_null() {
            return false;
        }
        AXUIElementSetMessagingTimeout(app, 0.15);
        let win = ax_get(app, "AXFocusedWindow");
        let full = !win.is_null() && ax_true(win, "AXFullScreen");
        if !win.is_null() {
            CFRelease(win);
        }
        CFRelease(app);
        full
    }
}

/// Windows Cat Key couldn't fit (an app with a smallest size of its own), so it doesn't keep
/// trying: (pid, frame rounded).
static GAVE_UP: std::sync::Mutex<Vec<(i32, [i32; 4])>> = std::sync::Mutex::new(Vec::new());

/// The main screen (x, y, w, h in points) and where its free part starts under the menu bar.
fn room_screen() -> Option<((f64, f64, f64, f64), f64)> {
    let s = screen_at(1.0, 1.0)?;
    static TOP: std::sync::Mutex<Option<(Instant, f64)>> = std::sync::Mutex::new(None);
    let top = {
        let mut t = TOP.lock().unwrap_or_else(|e| e.into_inner());
        match *t {
            Some((at, v)) if at.elapsed() < Duration::from_secs(5) => v,
            _ => {
                let v = crate::mac_win::visible_area().map(|a| a.1).unwrap_or(24.0);
                *t = Some((Instant::now(), v));
                v
            }
        }
    };
    Some(((s.full.x, s.full.y, s.full.w, s.full.h), top))
}

/// Cat Key's own windows (Cat Finder, the main window…) keep the Cat Dock's room too, like
/// every other app's: zoomed or filled against the bar, they stop at it.
pub fn keep_room_own(app: &tauri::AppHandle, edge: &str, room: f64) {
    use tauri::Manager;
    if room < 8.0 || unsafe { CGEventSourceButtonState(0, 0) } {
        return;
    }
    let Some((screen, top)) = room_screen() else { return };
    for (label, w) in app.webview_windows() {
        if !matches!(label.as_str(), "main" | "finder" | "catgpt-hub") || !w.is_visible().unwrap_or(false) || w.is_minimized().unwrap_or(false) || w.is_fullscreen().unwrap_or(false) {
            continue;
        }
        let k = w.scale_factor().unwrap_or(2.0).max(1.0);
        let (Ok(p), Ok(sz)) = (w.outer_position(), w.outer_size()) else { continue };
        let f = (p.x as f64 / k, p.y as f64 / k, sz.width as f64 / k, sz.height as f64 / k);
        if let Some(to) = catkey_core::switcher::fit_to_room(f, screen, top, edge, room) {
            // Sized first: a Mac keeps a window's bottom-left corner put when it's resized.
            let _ = w.set_size(tauri::LogicalSize::new(to.2, to.3));
            let _ = w.set_position(tauri::LogicalPosition::new(to.0, to.1));
        }
    }
}

/// Keep the Cat Dock's room free, like the Windows taskbar: the app in front's windows
/// that were maximized, filled or tiled against the dock's side stop at the bar.
/// Needs Accessibility (the keyboard needs it anyway); does nothing while a mouse button
/// is down (you may be dragging a window right now).
pub fn keep_room(edge: &str, room: f64) {
    if room < 8.0 {
        return;
    }
    let Some(pid) = front_pid() else { return };
    unsafe {
        if !AXIsProcessTrusted() || CGEventSourceButtonState(0, 0) {
            return;
        }
    }
    let Some((screen, top)) = room_screen() else { return };
    unsafe {
        let app = AXUIElementCreateApplication(pid);
        if app.is_null() {
            return;
        }
        AXUIElementSetMessagingTimeout(app, 0.15);
        let wins = ax_get(app, "AXWindows");
        if !wins.is_null() {
            for i in 0..CFArrayGetCount(wins).min(24) {
                let win = CFArrayGetValueAtIndex(wins, i);
                if win.is_null() || ax_true(win, "AXFullScreen") || ax_true(win, "AXMinimized") {
                    continue;
                }
                if ax_string(win, "AXSubrole").as_deref() != Some("AXStandardWindow") {
                    continue;
                }
                let Some(f) = ax_frame(win) else { continue };
                let key = (pid, [f.0 as i32, f.1 as i32, f.2 as i32, f.3 as i32]);
                let Some(to) = catkey_core::switcher::fit_to_room(f, screen, top, edge, room) else { continue };
                if GAVE_UP.lock().map(|g| g.contains(&key)).unwrap_or(false) {
                    continue;
                }
                ax_set_frame(win, to.0, to.1, to.2, to.3);
                if ax_frame(win).map(|n| catkey_core::switcher::fit_to_room(n, screen, top, edge, room).is_some()).unwrap_or(true) {
                    let mut g = GAVE_UP.lock().unwrap_or_else(|e| e.into_inner());
                    if g.len() > 64 {
                        g.clear();
                    }
                    g.push(key);
                }
            }
            CFRelease(wins);
        }
        CFRelease(app);
    }
}

// ------------------------------------------------------------------ room beside the notch

/// How much of the menu bar is free on each side of the notch (points): from the notch's
/// left edge back to the app's last menu, and from its right edge to the first menu bar icon.
/// `None` for a side Cat Key can't tell (the menus need Accessibility).
pub fn menu_bar_room(notch_left: f64, notch_right: f64, bar_h: f64) -> (Option<f64>, Option<f64>) {
    let own = std::process::id() as i32;
    // Right: the menu bar icons are little windows of their own, one level over the menu bar.
    let mut right: Option<f64> = Some(notch_right + 400.0);
    unsafe {
        let list = CGWindowListCopyWindowInfo(ON_SCREEN_ONLY, 0);
        if list.is_null() {
            right = None;
        } else {
            for i in 0..CFArrayGetCount(list) {
                let d = CFArrayGetValueAtIndex(list, i);
                if d.is_null() || number(d, kCGWindowLayer) != Some(25) || number(d, kCGWindowOwnerPID) == Some(own as i64) {
                    continue;
                }
                let mut r = CGRect::default();
                let b = CFDictionaryGetValue(d, kCGWindowBounds);
                if b.is_null() || !CGRectMakeWithDictionaryRepresentation(b, &mut r) || r.origin.y > bar_h || r.size.width < 2.0 {
                    continue;
                }
                if r.origin.x + r.size.width > notch_right - 2.0 && r.origin.x < notch_right + 400.0 {
                    right = right.map(|v| v.min(r.origin.x.max(notch_right)));
                }
            }
            CFRelease(list);
        }
    }
    // Left: the menus of the app in front, through Accessibility.
    let mut left: Option<f64> = None;
    if let Some((_, pid)) = crate::win::front_app() {
        unsafe {
            if AXIsProcessTrusted() {
                let app = AXUIElementCreateApplication(pid);
                if !app.is_null() {
                    AXUIElementSetMessagingTimeout(app, 0.15);
                    let bar = ax_get(app, "AXMenuBar");
                    if !bar.is_null() {
                        let kids = ax_get(bar, "AXChildren");
                        if !kids.is_null() {
                            let mut end = 0.0f64;
                            for i in 0..CFArrayGetCount(kids) {
                                let k = CFArrayGetValueAtIndex(kids, i);
                                if let Some((x, _, w, _)) = (!k.is_null()).then(|| ax_frame(k)).flatten() {
                                    if w > 0.0 && x < notch_left + 1.0 {
                                        end = end.max(x + w);
                                    }
                                }
                            }
                            left = Some(end);
                            CFRelease(kids);
                        }
                        CFRelease(bar);
                    }
                    CFRelease(app);
                }
            }
        }
    }
    (left.map(|e| (notch_left - e).max(0.0)), right.map(|x| (x - notch_right).max(0.0)))
}

// ------------------------------------------------------------------ macOS's own permission boxes

/// The app showing a permission box of macOS's own right now ("Cat Key would like to…"), if
/// one is on screen: its process id.
pub fn permission_prompt() -> Option<i32> {
    const OWNERS: [&str; 5] = ["universalAccessAuthWarn", "UserNotificationCenter", "tccd", "SecurityAgent", "CoreServicesUIAgent"];
    unsafe {
        let list = CGWindowListCopyWindowInfo(ON_SCREEN_ONLY, 0);
        if list.is_null() {
            return None;
        }
        let mut found = None;
        for i in 0..CFArrayGetCount(list) {
            let d = CFArrayGetValueAtIndex(list, i);
            if d.is_null() {
                continue;
            }
            let Some(owner) = string(d, kCGWindowOwnerName) else { continue };
            if !OWNERS.contains(&owner.as_str()) || float(d, kCGWindowAlpha).unwrap_or(1.0) <= 0.01 {
                continue;
            }
            let mut r = CGRect::default();
            let b = CFDictionaryGetValue(d, kCGWindowBounds);
            if b.is_null() || !CGRectMakeWithDictionaryRepresentation(b, &mut r) || r.size.width < 120.0 || r.size.height < 80.0 {
                continue;
            }
            found = number(d, kCGWindowOwnerPID).map(|p| p as i32);
            break;
        }
        CFRelease(list);
        found
    }
}

/// Bring macOS's permission box to the front (over Cat Key and anything else).
pub fn raise_prompt(pid: i32) {
    autoreleasepool(|_| {
        if let Some(a) = NSRunningApplication::runningApplicationWithProcessIdentifier(pid) {
            #[allow(deprecated)]
            a.activateWithOptions(NSApplicationActivationOptions::ActivateIgnoringOtherApps);
        }
    });
}

/// After asking macOS for a permission: if its question came up, bring it to the front
/// (over Cat Key's own windows, which would otherwise hide it). True when it did.
pub fn prompt_to_front(wait_ms: u64) -> bool {
    let until = Instant::now() + Duration::from_millis(wait_ms);
    while Instant::now() < until {
        if let Some(pid) = permission_prompt() {
            raise_prompt(pid);
            // Once more a moment later: a window that opens just after can cover it again.
            std::thread::sleep(Duration::from_millis(700));
            if let Some(pid) = permission_prompt() {
                raise_prompt(pid);
            }
            return true;
        }
        std::thread::sleep(Duration::from_millis(120));
    }
    false
}


/// The front window of an app: (x, y, w, h) in points from the top left (Drift flies it).
pub fn top_window_of(pid: i32) -> Option<(f64, f64, f64, f64)> {
    unsafe {
        let list = CGWindowListCopyWindowInfo(ON_SCREEN_ONLY | EXCLUDE_DESKTOP, 0);
        if list.is_null() {
            return None;
        }
        let mut found = None;
        for i in 0..CFArrayGetCount(list) {
            let d = CFArrayGetValueAtIndex(list, i);
            if d.is_null() || number(d, kCGWindowLayer).unwrap_or(1) != 0 || number(d, kCGWindowOwnerPID).map(|p| p as i32) != Some(pid) {
                continue;
            }
            let mut r = CGRect::default();
            let b = CFDictionaryGetValue(d, kCGWindowBounds);
            if b.is_null() || !CGRectMakeWithDictionaryRepresentation(b, &mut r) || r.size.width < 40.0 || r.size.height < 40.0 {
                continue;
            }
            found = Some((r.origin.x, r.origin.y, r.size.width, r.size.height));
            break;
        }
        CFRelease(list);
        found
    }
}

/// Is the app hidden (⌘H, or Drift)?
pub fn is_hidden(pid: i32) -> bool {
    autoreleasepool(|_| NSRunningApplication::runningApplicationWithProcessIdentifier(pid).map(|a| a.isHidden()).unwrap_or(false))
}

/// Move and size an app's main window (points from the top left of the main screen).
pub fn move_app_window(pid: i32, x: f64, y: f64, w: f64, h: f64) -> bool {
    unsafe {
        let app = AXUIElementCreateApplication(pid);
        if app.is_null() {
            return false;
        }
        let mut win = ax_get(app, "AXMainWindow");
        if win.is_null() {
            win = ax_get(app, "AXFocusedWindow");
        }
        let ok = !win.is_null();
        if ok {
            ax_set_frame(win, x, y, w, h);
            CFRelease(win);
        }
        CFRelease(app);
        ok
    }
}

pub fn is_running(pid: i32) -> bool {
    autoreleasepool(|_| NSRunningApplication::runningApplicationWithProcessIdentifier(pid).map(|a| !a.isTerminated()).unwrap_or(false))
}
