//! See-through windows (the CatGPT wheel, the Dock, tips, the cat walk…) clip themselves
//! to what they show. On some Windows PCs the graphics driver draws a see-through window's
//! empty parts as a solid box; clipped, nothing around the cat or the wheel can show, and
//! clicks between the petals reach the app underneath.
//!
//! On a Mac the window isn't cut; instead it lets the pointer through wherever its page
//! draws nothing (the island, the Cat Dock and the widgets), and tells the page where the
//! pointer is while it's over what it draws: a Mac only tells the window you're typing in
//! about the pointer, and these never take the keyboard.

use serde::Deserialize;
use tauri::{Manager, Runtime, WebviewWindow, WebviewWindowBuilder};

/// A see-through window. On Windows it draws without a "redirection surface": the page is
/// composed straight onto the screen with its own see-through parts. The older way (the
/// window as a sheet of glass) shows as a solid dark or light box when Windows'
/// transparency effects are off, or on some graphics drivers.
pub trait SeeThrough {
    fn see_through(self) -> Self;
}

impl<'a, R: Runtime, M: Manager<R>> SeeThrough for WebviewWindowBuilder<'a, R, M> {
    fn see_through(self) -> Self {
        let b = self.transparent(true);
        #[cfg(windows)]
        let b = b.no_redirection_bitmap(true);
        b
    }
}

/// A shape in CSS pixels from the window's top-left: a rounded box, or an ellipse when the
/// corner radius is half the smaller side or more.
#[derive(Deserialize, Debug, Clone, Copy)]
#[cfg_attr(not(any(windows, target_os = "macos")), allow(dead_code))]
pub struct Shape {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    #[serde(default)]
    r: f64,
}

/// Hide a window, also one shown "quietly" (without taking the focus) straight through
/// Windows: the window library never heard it was shown, so its own hide did nothing.
/// That left the switcher as an invisible ghost over the screen and the recording pill
/// standing after Stop.
pub fn hide<R: Runtime>(w: &WebviewWindow<R>) {
    #[cfg(windows)]
    if let Ok(h) = w.hwnd() {
        unsafe {
            windows_sys::Win32::UI::WindowsAndMessaging::ShowWindow(h.0 as windows_sys::Win32::Foundation::HWND, windows_sys::Win32::UI::WindowsAndMessaging::SW_HIDE);
        }
    }
    let _ = w.hide();
}

/// Clip the calling window to these shapes; none: nothing shows (nothing to show). Off the
/// main thread: the window's own work (and every other window's) carries on meanwhile.
/// `seq` counts up with every shape a page sends: one that arrives after a newer one is
/// already in place is old news, and skipped (they're worked on side by side).
#[tauri::command(async)]
pub fn shape_window(window: WebviewWindow, shapes: Vec<Shape>, seq: Option<u64>) {
    static LAST: std::sync::Mutex<Vec<(String, u64)>> = std::sync::Mutex::new(Vec::new());
    // Held while the shape goes in: one at a time, in order.
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(n) = seq {
        let label = window.label().to_string();
        match last.iter_mut().find(|(l, _)| *l == label) {
            Some(e) if e.1 >= n && n != 0 => return,
            Some(e) => e.1 = n,
            None => last.push((label, n)),
        }
    }
    #[cfg(windows)]
    win::apply(&window, &shapes);
    #[cfg(target_os = "macos")]
    mac::apply(&window, &shapes);
    #[cfg(not(any(windows, target_os = "macos")))]
    let _ = (window, shapes);
    drop(last);
}

/// Shape a window as one circle, from here (a Drift bubble: its shape never waits for the
/// page to measure it, so it can't be cut to nothing).
pub fn circle(window: &WebviewWindow, x: f64, y: f64, d: f64) {
    rounded(window, x, y, d, d, d);
}

/// Shape a window as one rounded box, from here (before its page has measured itself).
pub fn rounded(window: &WebviewWindow, x: f64, y: f64, w: f64, h: f64, r: f64) {
    shape_window(window.clone(), vec![Shape { x, y, w, h, r }], Some(0));
}

/// A shaped window moved or came up (Mac): look at where it is now.
#[cfg_attr(not(target_os = "macos"), allow(unused_variables, dead_code))]
pub fn moved(w: &WebviewWindow) {
    #[cfg(target_os = "macos")]
    mac::refresh(w.label());
}

/// What a window draws right now, as one box in points on the screen (Mac): x, y, w, h.
#[cfg(target_os = "macos")]
pub fn solid_box(label: &str) -> Option<(f64, f64, f64, f64)> {
    mac::solid_box(label)
}

/// Where a window is, as last measured (points, Mac): x, y, w, h. Asking the window itself
/// waits for the main thread; this never does.
#[cfg(target_os = "macos")]
pub fn frame_of(label: &str) -> Option<(f64, f64, f64, f64)> {
    mac::frame_of(label)
}

#[cfg(target_os = "macos")]
mod mac {
    use super::Shape;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Mutex;
    use std::time::{Duration, Instant};
    use tauri::{Emitter, WebviewWindow};

    /// The windows that get the pointer told to their page (the rest only let it through).
    const FEED: [&str; 3] = ["island", "appdock", "widgets"];

    struct Tracked {
        win: WebviewWindow,
        label: String,
        shapes: Vec<Shape>,
        /// Where the window is: x, y, w, h in points from the top left of the main screen.
        frame: (f64, f64, f64, f64),
        visible: bool,
        looked: Instant,
        /// The window lets the pointer through right now.
        through: bool,
        /// Where the page was last told the pointer is (None: not over it).
        told: Option<(i32, i32)>,
    }

    static TRACKED: Mutex<Vec<Tracked>> = Mutex::new(Vec::new());
    static RUNNING: AtomicBool = AtomicBool::new(false);
    static MEASURING: AtomicBool = AtomicBool::new(false);

    /// Where a window is now and whether it shows: asked of the window itself (which waits
    /// for the main thread), so never while the list is held.
    fn measure(w: &WebviewWindow) -> Option<((f64, f64, f64, f64), bool)> {
        let (Ok(pos), Ok(size), Ok(k), Ok(vis)) = (w.outer_position(), w.outer_size(), w.scale_factor(), w.is_visible()) else {
            return None;
        };
        let k = if k > 0.0 { k } else { 1.0 };
        Some(((pos.x as f64 / k, pos.y as f64 / k, size.width as f64 / k, size.height as f64 / k), vis))
    }

    fn store(label: &str, got: Option<((f64, f64, f64, f64), bool)>) {
        let mut g = TRACKED.lock().unwrap_or_else(|e| e.into_inner());
        match got {
            Some((frame, visible)) => {
                if let Some(t) = g.iter_mut().find(|t| t.label == label) {
                    t.frame = frame;
                    t.visible = visible;
                    t.looked = Instant::now();
                }
            }
            // The window is gone.
            None => g.retain(|t| t.label != label),
        }
    }

    pub fn apply(w: &WebviewWindow, shapes: &[Shape]) {
        let label = w.label().to_string();
        let fresh = {
            let mut g = TRACKED.lock().unwrap_or_else(|e| e.into_inner());
            match g.iter_mut().find(|t| t.label == label) {
                Some(t) => {
                    t.shapes = shapes.to_vec();
                    t.win = w.clone();
                    false
                }
                None => {
                    g.push(Tracked { win: w.clone(), label: label.clone(), shapes: shapes.to_vec(), frame: (0.0, 0.0, 0.0, 0.0), visible: false, looked: Instant::now(), through: false, told: None });
                    true
                }
            }
        };
        if fresh {
            store(&label, measure(w));
            // Moved or resized: its new place at once, not up to a second and a half later
            // (the pointer was read against the old place meanwhile, so the wave grew under
            // the wrong icon).
            let (w2, l2) = (w.clone(), label.clone());
            w.on_window_event(move |e| {
                if matches!(e, tauri::WindowEvent::Moved(_) | tauri::WindowEvent::Resized(_) | tauri::WindowEvent::ScaleFactorChanged { .. }) {
                    let (w3, l3) = (w2.clone(), l2.clone());
                    std::thread::spawn(move || store(&l3, measure(&w3)));
                }
            });
            crate::log(&format!("shape: {label} lets the pointer through outside what it draws"));
        }
        if !RUNNING.swap(true, Ordering::SeqCst) {
            std::thread::Builder::new().name("catkey-pointer".into()).spawn(run).ok();
        }
    }

    pub fn refresh(label: &str) {
        let w = {
            let g = TRACKED.lock().unwrap_or_else(|e| e.into_inner());
            g.iter().find(|t| t.label == label).map(|t| t.win.clone())
        };
        if let Some(w) = w {
            store(label, measure(&w));
        }
    }

    pub fn frame_of(label: &str) -> Option<(f64, f64, f64, f64)> {
        let g = TRACKED.lock().unwrap_or_else(|e| e.into_inner());
        g.iter().find(|t| t.label == label && t.frame.2 > 0.0).map(|t| t.frame)
    }

    pub fn solid_box(label: &str) -> Option<(f64, f64, f64, f64)> {
        let g = TRACKED.lock().unwrap_or_else(|e| e.into_inner());
        let t = g.iter().find(|t| t.label == label)?;
        let mut b: Option<(f64, f64, f64, f64)> = None;
        for s in t.shapes.iter().filter(|s| s.w > 0.5 && s.h > 0.5) {
            let (l, tp, r, bt) = (s.x, s.y, s.x + s.w, s.y + s.h);
            b = Some(match b {
                None => (l, tp, r, bt),
                Some((a, c, d, e)) => (a.min(l), c.min(tp), d.max(r), e.max(bt)),
            });
        }
        let (l, tp, r, bt) = b?;
        Some((t.frame.0 + l, t.frame.1 + tp, r - l, bt - tp))
    }

    fn inside(s: &Shape, x: f64, y: f64) -> bool {
        const PAD: f64 = 1.0;
        if !(x >= s.x - PAD && x <= s.x + s.w + PAD && y >= s.y - PAD && y <= s.y + s.h + PAD) {
            return false;
        }
        // An ellipse (its radius is half its smaller side or more): inside the oval only.
        if s.r * 2.0 >= s.w.min(s.h) - 0.5 && s.w > 4.0 && s.h > 4.0 {
            let (cx, cy, rx, ry) = (s.x + s.w / 2.0, s.y + s.h / 2.0, s.w / 2.0 + PAD, s.h / 2.0 + PAD);
            let (dx, dy) = ((x - cx) / rx, (y - cy) / ry);
            return dx * dx + dy * dy <= 1.0;
        }
        true
    }

    /// Watch the pointer: over something a window draws, that window takes it (and its page
    /// hears where it is); anywhere else it goes through to whatever is underneath.
    fn run() {
        // Where the pointer was on the last look, and how many looks it has stayed there.
        let mut last_at: Option<(f64, f64)> = None;
        let mut still: u32 = 0;
        loop {
            // Now and then, where each window is. Asking a window waits for the main thread,
            // which can be busy for a while: done on a thread of its own, so the pointer never
            // stalls behind it (it did, and the Dock's wave froze and caught up in jumps).
            let stale: Vec<(String, WebviewWindow)> = {
                let mut g = TRACKED.lock().unwrap_or_else(|e| e.into_inner());
                g.iter_mut()
                    .filter(|t| t.looked.elapsed() > Duration::from_millis(1500))
                    .map(|t| {
                        t.looked = Instant::now();
                        (t.label.clone(), t.win.clone())
                    })
                    .collect()
            };
            if !stale.is_empty() && !MEASURING.swap(true, Ordering::SeqCst) {
                std::thread::spawn(move || {
                    for (label, w) in stale {
                        store(&label, measure(&w));
                    }
                    MEASURING.store(false, Ordering::SeqCst);
                });
            }
            let mut near = false;
            let mut through: Vec<(WebviewWindow, bool)> = Vec::new();
            let mut tell: Vec<(WebviewWindow, String, Option<[i32; 2]>)> = Vec::new();
            let at = crate::mac_switch::pointer();
            match (at, last_at) {
                (Some(p), Some(q)) if (p.0 - q.0).abs() < 0.5 && (p.1 - q.1).abs() < 0.5 => still = still.saturating_add(1),
                _ => still = 0,
            }
            last_at = at;
            if let Some((px, py)) = at {
                let mut g = TRACKED.lock().unwrap_or_else(|e| e.into_inner());
                for t in g.iter_mut() {
                    let (fx, fy, fw, fh) = t.frame;
                    let over_window = t.visible && px >= fx && px < fx + fw && py >= fy && py < fy + fh;
                    let (lx, ly) = (px - fx, py - fy);
                    // Near what a window draws (not just inside its window, which for the
                    // widgets is the whole screen): that's where the pointer is watched closely.
                    const CLOSE: f64 = 70.0;
                    near |= over_window && t.shapes.iter().filter(|s| s.w > 0.5 && s.h > 0.5).any(|s| lx >= s.x - CLOSE && lx <= s.x + s.w + CLOSE && ly >= s.y - CLOSE && ly <= s.y + s.h + CLOSE);
                    let mut hit = over_window && t.shapes.iter().any(|s| inside(s, lx, ly));
                    // Already over it, and still within a few points of what it draws: still
                    // over it. What it draws moves while it animates (the Dock rising, an icon
                    // growing) and its outline catches up a frame later; without this the page
                    // was told "gone" and "back" over and over as the pointer crossed the gap.
                    if !hit && over_window && t.told.is_some() {
                        const NEAR: f64 = 10.0;
                        hit = t.shapes.iter().filter(|s| s.w > 0.5 && s.h > 0.5).any(|s| lx >= s.x - NEAR && lx <= s.x + s.w + NEAR && ly >= s.y - NEAR && ly <= s.y + s.h + NEAR);
                    }
                    if hit == t.through {
                        t.through = !hit;
                        through.push((t.win.clone(), !hit));
                    }
                    if FEED.contains(&t.label.as_str()) {
                        let at = hit.then(|| (lx.round() as i32, ly.round() as i32));
                        if at != t.told {
                            t.told = at;
                            tell.push((t.win.clone(), t.label.clone(), at.map(|(x, y)| [x, y])));
                        }
                    }
                }
            }
            for (w, on) in through {
                let _ = w.set_ignore_cursor_events(on);
            }
            for (w, label, at) in tell {
                let _ = w.emit_to(label.as_str(), "ck://hover", at);
            }
            // Moving near what a window draws: about 120 times a second, so the Dock's wave keeps
            // up with the pointer. Moving elsewhere: 30 times. Resting: about 12 times, and the
            // first move is caught within a frame or two.
            let wait = if still > 6 { 80 } else if near { 8 } else { 33 };
            std::thread::sleep(Duration::from_millis(wait));
        }
    }
}

#[cfg(windows)]
mod win {
    use super::Shape;
    use std::sync::Mutex;
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_BORDER_COLOR, DWMWA_WINDOW_CORNER_PREFERENCE};
    use windows_sys::Win32::Foundation::RECT;
    use windows_sys::Win32::Graphics::Gdi::{
        CombineRgn, CreateEllipticRgn, CreateRectRgn, CreateRoundRectRgn, DeleteObject, ExtCreateRegion, SetWindowRgn, HRGN, RDH_RECTANGLES,
        RGNDATA, RGNDATAHEADER, RGN_OR,
    };

    /// Windows we've already told not to round their corners or draw a border.
    static PLAIN: Mutex<Vec<isize>> = Mutex::new(Vec::new());

    pub fn apply(window: &tauri::WebviewWindow, shapes: &[Shape]) {
        let Ok(h) = window.hwnd() else { return };
        let hwnd = h.0 as HWND;
        let k = window.scale_factor().unwrap_or(1.0);
        unsafe {
            if plain(hwnd) {
                crate::log(&format!("shape: {} cut to {} parts", window.label(), shapes.len()));
            }
            // Square pieces (the rows of an outline: most of them) go in all at once; only the
            // round ones are added one by one. Hundreds of pieces, one at a time, took long
            // enough to hold up the window several times a second.
            let mut rects: Vec<RECT> = Vec::with_capacity(shapes.len());
            let mut round: Vec<(i32, i32, i32, i32, Option<i32>)> = Vec::new();
            for s in shapes {
                if !(s.w > 0.5 && s.h > 0.5) {
                    continue;
                }
                let l = (s.x * k).floor() as i32;
                let t = (s.y * k).floor() as i32;
                let r = ((s.x + s.w) * k).ceil() as i32 + 1;
                let b = ((s.y + s.h) * k).ceil() as i32 + 1;
                if s.r * 2.0 >= s.w.max(s.h) - 0.5 {
                    // As round as its longer side: a circle, or an oval asked for outright.
                    round.push((l, t, r, b, None));
                } else if s.r * 2.0 >= s.w.min(s.h) - 0.5 {
                    // Fully round ends on a long box (the resting notch: 204 by 32 with 17px
                    // corners): a pill. This used to be cut as one wide ellipse, which shaved
                    // the island's bottom corners off flat once it settled.
                    let d = ((r - l).min(b - t)).max(2);
                    round.push((l, t, r, b, Some(d)));
                } else {
                    let d = (s.r * 2.0 * k).round().max(0.0) as i32;
                    if d < 2 {
                        rects.push(RECT { left: l, top: t, right: r, bottom: b });
                    } else {
                        round.push((l, t, r, b, Some(d)));
                    }
                }
            }
            let all: HRGN = squares(&rects);
            for (l, t, r, b, d) in round {
                let one = match d {
                    None => CreateEllipticRgn(l, t, r, b),
                    Some(d) => CreateRoundRectRgn(l, t, r, b, d, d),
                };
                CombineRgn(all, all, one, RGN_OR);
                DeleteObject(one);
            }
            // Windows owns the region from here on.
            SetWindowRgn(hwnd, all, 1);
        }
    }

    /// One region from many rectangles, made in one go.
    unsafe fn squares(rects: &[RECT]) -> HRGN {
        if rects.is_empty() {
            return CreateRectRgn(0, 0, 0, 0);
        }
        let head = std::mem::size_of::<RGNDATAHEADER>();
        let body = std::mem::size_of_val(rects);
        // RGNDATA is the header followed by the rectangles; u64s keep it aligned.
        let mut buf = vec![0u64; (head + body).div_ceil(8)];
        let bound = rects.iter().fold(rects[0], |a, r| RECT {
            left: a.left.min(r.left),
            top: a.top.min(r.top),
            right: a.right.max(r.right),
            bottom: a.bottom.max(r.bottom),
        });
        let hdr = RGNDATAHEADER { dwSize: head as u32, iType: RDH_RECTANGLES, nCount: rects.len() as u32, nRgnSize: body as u32, rcBound: bound };
        let base = buf.as_mut_ptr() as *mut u8;
        std::ptr::copy_nonoverlapping(&hdr as *const RGNDATAHEADER as *const u8, base, head);
        std::ptr::copy_nonoverlapping(rects.as_ptr() as *const u8, base.add(head), body);
        let r = ExtCreateRegion(std::ptr::null(), (head + body) as u32, base as *const RGNDATA);
        if r.is_null() {
            // Too many for one go on this PC: add them one by one after all.
            let all = CreateRectRgn(0, 0, 0, 0);
            for q in rects {
                let one = CreateRectRgn(q.left, q.top, q.right, q.bottom);
                CombineRgn(all, all, one, RGN_OR);
                DeleteObject(one);
            }
            return all;
        }
        r
    }

    /// Windows 11 rounds the corners of windows and may draw a thin border on them; a
    /// see-through window wants neither. True the first time for a window.
    unsafe fn plain(hwnd: HWND) -> bool {
        let key = hwnd as isize;
        let mut done = PLAIN.lock().unwrap_or_else(|e| e.into_inner());
        if done.contains(&key) {
            return false;
        }
        let corner: u32 = 1; // DWMWCP_DONOTROUND
        let none: u32 = 0xFFFF_FFFE; // DWMWA_COLOR_NONE
        DwmSetWindowAttribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE as u32, &corner as *const u32 as *const _, 4);
        DwmSetWindowAttribute(hwnd, DWMWA_BORDER_COLOR as u32, &none as *const u32 as *const _, 4);
        done.push(key);
        true
    }
}
