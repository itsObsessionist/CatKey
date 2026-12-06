//! Drops on the island while Cat Key runs as administrator (admin mode), on Windows.
//!
//! Windows lets no ordinary drag-and-drop from Explorer (or any app that doesn't run as
//! administrator) reach an app that does. What it still lets through is the older kind: files,
//! sent as WM_DROPFILES to a window that says it takes them and lets those messages in. The
//! island's own window can't be that window: what's under the pointer there is the web view's,
//! another process's, and Windows stops at it.
//!
//! So, only while you drag something to the island: a plain window of Cat Key's own, see-through
//! (one step from invisible, so it still counts as being there), lies over the island and takes
//! the files. The island opens as it does for any drop. A drag is a press that started somewhere
//! else and comes to the island with the button still down; a click on the island never is.

use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::GetDpiForWindow;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
use windows_sys::Win32::UI::Shell::{DragFinish, DragQueryFileW, HDROP};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    ChangeWindowMessageFilterEx, CreateWindowExW, DefWindowProcW, DispatchMessageW, GetCursorPos, GetMessageW,
    GetWindowRect, IsWindowVisible, RegisterClassW, SetLayeredWindowAttributes, SetWindowPos, ShowWindow, TranslateMessage,
    HWND_TOPMOST, LWA_ALPHA, MA_NOACTIVATE, MSG, MSGFLT_ALLOW, SWP_NOACTIVATE, SWP_SHOWWINDOW, SW_HIDE, WM_COPYDATA,
    WM_DROPFILES, WM_MOUSEACTIVATE, WNDCLASSW, WS_EX_ACCEPTFILES, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
    WS_EX_TOPMOST, WS_POPUP,
};

const VK_LBUTTON: i32 = 0x01;
const WM_COPYGLOBALDATA: u32 = 0x0049;

/// The island's window, and the catcher's.
static ISLAND: AtomicIsize = AtomicIsize::new(0);
static CATCHER: AtomicIsize = AtomicIsize::new(0);
static STARTED: AtomicBool = AtomicBool::new(false);
/// A drop came in while the catcher was up.
static GOT: AtomicBool = AtomicBool::new(false);

/// Start catching for this island window (admin mode only; once).
pub fn start(island: isize) {
    ISLAND.store(island, Ordering::SeqCst);
    if STARTED.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::Builder::new().name("drop-catcher".into()).spawn(window_thread).ok();
    std::thread::Builder::new().name("drop-watch".into()).spawn(watch).ok();
}

fn window_thread() {
    unsafe {
        let class = crate::win::wide("CatKeyDropCatcher");
        let hinst = GetModuleHandleW(null());
        let mut wc: WNDCLASSW = std::mem::zeroed();
        wc.lpfnWndProc = Some(proc_);
        wc.hInstance = hinst;
        wc.lpszClassName = class.as_ptr();
        RegisterClassW(&wc);
        let ex = WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_ACCEPTFILES | WS_EX_NOACTIVATE;
        let hwnd = CreateWindowExW(ex, class.as_ptr(), null(), WS_POPUP, 0, 0, 1, 1, null_mut(), null_mut(), hinst, null());
        if hwnd.is_null() {
            crate::log("drops: no catcher window; drops on the island won't work in admin mode");
            return;
        }
        // One step from invisible: Windows still counts it as there for a drop.
        SetLayeredWindowAttributes(hwnd, 0, 1, LWA_ALPHA);
        for m in [WM_DROPFILES, WM_COPYDATA, WM_COPYGLOBALDATA] {
            ChangeWindowMessageFilterEx(hwnd, m, MSGFLT_ALLOW, null_mut());
        }
        CATCHER.store(hwnd as isize, Ordering::SeqCst);
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

unsafe extern "system" fn proc_(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_MOUSEACTIVATE => MA_NOACTIVATE as LRESULT,
        WM_DROPFILES => {
            let h = wp as HDROP;
            let n = DragQueryFileW(h, u32::MAX, null_mut(), 0);
            let mut paths = Vec::new();
            for i in 0..n.min(500) {
                let len = DragQueryFileW(h, i, null_mut(), 0) as usize;
                let mut buf = vec![0u16; len + 1];
                DragQueryFileW(h, i, buf.as_mut_ptr(), buf.len() as u32);
                paths.push(String::from_utf16_lossy(&buf[..len]));
            }
            DragFinish(h);
            GOT.store(true, Ordering::SeqCst);
            ShowWindow(hwnd, SW_HIDE);
            crate::log(&format!("drops: {} dropped on the island (admin mode)", paths.len()));
            if !paths.is_empty() {
                std::thread::spawn(move || {
                    crate::dock::dropped(paths, String::new());
                    crate::dock::drag_phase("drop", "island");
                });
            }
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

fn down() -> bool {
    unsafe { (GetAsyncKeyState(VK_LBUTTON) as u16 & 0x8000) != 0 }
}

fn cursor() -> (i32, i32) {
    let mut p = POINT { x: 0, y: 0 };
    unsafe { GetCursorPos(&mut p) };
    (p.x, p.y)
}

/// Where a drag counts as coming to the island (the notch and a little around it), and the
/// island's whole window (where the catcher lies), both in screen pixels.
fn spots() -> Option<(RECT, RECT)> {
    let isl = ISLAND.load(Ordering::SeqCst) as HWND;
    if isl.is_null() {
        return None;
    }
    unsafe {
        if IsWindowVisible(isl) == 0 {
            return None;
        }
        let mut r: RECT = std::mem::zeroed();
        if GetWindowRect(isl, &mut r) == 0 || r.right - r.left < 50 {
            return None;
        }
        let k = GetDpiForWindow(isl).max(96) as i32;
        let half = 300 * k / 96;
        let cx = (r.left + r.right) / 2;
        let zone = RECT { left: cx - half, top: r.top, right: cx + half, bottom: r.top + 130 * k / 96 };
        Some((zone, r))
    }
}

fn inside(r: &RECT, (x, y): (i32, i32)) -> bool {
    x >= r.left && x < r.right && y >= r.top && y < r.bottom
}

fn watch() {
    let mut was_down = false;
    let mut press: Option<((i32, i32), Instant, bool)> = None;
    let mut up_since: Option<Instant> = None;
    let mut away_since: Option<Instant> = None;
    let mut shown = false;
    loop {
        std::thread::sleep(Duration::from_millis(if shown || was_down { 30 } else { 60 }));
        let catcher = CATCHER.load(Ordering::SeqCst) as HWND;
        if catcher.is_null() {
            continue;
        }
        let now_down = down();
        let at = cursor();
        let spots = spots();
        if now_down && !was_down {
            // Where the press started: a press on the island itself is a click, not a drag to it.
            let on_island = spots.map(|(_, w)| inside(&w, at)).unwrap_or(false);
            press = Some((at, Instant::now(), on_island));
        }
        was_down = now_down;

        if !shown {
            if let (true, Some((from, when, on_island)), Some((zone, win))) = (now_down, press, spots) {
                let moved = (at.0 - from.0).abs() + (at.1 - from.1).abs();
                if !on_island && moved > 40 && when.elapsed() > Duration::from_millis(150) && inside(&zone, at) {
                    GOT.store(false, Ordering::SeqCst);
                    unsafe {
                        SetWindowPos(catcher, HWND_TOPMOST, win.left, win.top, win.right - win.left, win.bottom - win.top, SWP_NOACTIVATE | SWP_SHOWWINDOW);
                    }
                    shown = true;
                    up_since = None;
                    away_since = None;
                    crate::dock::drag_phase("enter", "island");
                }
            }
            continue;
        }

        // The catcher is up: the drop comes as WM_DROPFILES (on its own thread), or the drag
        // ends elsewhere, or leaves.
        if GOT.load(Ordering::SeqCst) {
            shown = false;
            press = None;
            continue;
        }
        let over = spots.map(|(_, w)| inside(&w, at)).unwrap_or(false);
        let gone = if now_down {
            up_since = None;
            if over {
                away_since = None;
                false
            } else {
                away_since.get_or_insert_with(Instant::now).elapsed() > Duration::from_millis(350)
            }
        } else {
            // Let go: the drop's message takes a moment to come.
            up_since.get_or_insert_with(Instant::now).elapsed() > Duration::from_millis(700)
        };
        if gone {
            unsafe { ShowWindow(catcher, SW_HIDE) };
            shown = false;
            press = None;
            if !GOT.load(Ordering::SeqCst) {
                crate::dock::drag_phase("leave", "island");
            }
        }
    }
}
