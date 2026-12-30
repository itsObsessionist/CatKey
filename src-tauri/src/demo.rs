//! The demo film's footage ("--demo-film", Windows, P-153): Cat Key used the way a person uses it,
//! on a real desktop the build records. Keys and the pointer go in as a person's would (the
//! keyboard hook sees them as real), at a person's pace. Each step is logged with its second from
//! the start ("demo: 12.4 s cat spot with the Windows key"), so the shot list can point at it.
//!
//! The build opens two Notepads first (one with words to copy, one empty) and records the screen.
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager};
use windows_sys::Win32::Foundation::{HWND, LPARAM, RECT};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    MapVirtualKeyW, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP,
    MOUSEINPUT,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetClassNameW, GetWindowRect, GetWindowTextW, GetWindowThreadProcessId, IsWindowVisible, PostMessageW, SetCursorPos, SetForegroundWindow, SetWindowPos, ShowWindow, SWP_NOZORDER, SW_HIDE,
    WM_CLOSE,
};

static T0: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();

fn mark(what: &str) {
    tidy();
    let t = T0.get_or_init(Instant::now).elapsed().as_secs_f64();
    crate::log(&format!("demo: {t:.1} s {what}"));
}

/// The build machine's own pop-ups (Windows Server's "System Properties" note about its paging
/// file) are no part of the film.
fn tidy() {
    for (h, class, title) in windows() {
        if class == "#32770" && ["System Properties", "Performance Options", "Change Computer Performance Settings"].contains(&title.as_str()) {
            unsafe {
                PostMessageW(h, WM_CLOSE, 0, 0);
            }
        }
    }
}

/// The Windows key, and Cat Spot up and listening, as it is when a person presses it. (On the
/// build's machine Windows sometimes keeps the keyboard with the window in front: then Cat Spot
/// gets it the way a click on it would give it.)
fn spot_up(app: &AppHandle) {
    tap(0x5B);
    for attempt in 0..2 {
        for _ in 0..30 {
            if shown(app, "switch") {
                break;
            }
            wait(50);
        }
        if shown(app, "switch") || attempt == 1 {
            break;
        }
        tap(0x5B);
    }
    wait(350);
    if let Some(w) = app.get_webview_window("switch") {
        if !w.is_focused().unwrap_or(false) {
            crate::log("demo: Cat Spot is up; giving it the keyboard");
            let _ = w.set_focus();
        }
    }
}

/// Esc, and Cat Spot away (put away for sure, so the next press opens it again).
fn spot_away(app: &AppHandle) {
    tap(0x1B);
    wait(500);
    if shown(app, "switch") {
        crate::switcher::ci_close();
        wait(300);
    }
}

fn wait(ms: u64) {
    std::thread::sleep(Duration::from_millis(ms));
}

/// A key, stamped as a person's (the hook takes it like a real press).
fn key(vk: u16, up: bool) {
    let scan = unsafe { MapVirtualKeyW(vk as u32, 0) } as u16;
    let ext = if matches!(vk, 0x5B | 0x5C | 0x25..=0x28 | 0x2D | 0x2E) { KEYEVENTF_EXTENDEDKEY } else { 0 };
    let k = INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: vk, wScan: scan, dwFlags: ext | if up { KEYEVENTF_KEYUP } else { 0 }, time: 0, dwExtraInfo: crate::hook::PERSON } },
    };
    unsafe {
        SendInput(1, &k, std::mem::size_of::<INPUT>() as i32);
    }
}

fn tap(vk: u16) {
    key(vk, false);
    wait(60);
    key(vk, true);
}

fn chord(mods: &[u16], vk: u16) {
    for &m in mods {
        key(m, false);
        wait(30);
    }
    tap(vk);
    for &m in mods.iter().rev() {
        key(m, true);
        wait(20);
    }
}

/// Typed a letter at a time, at a quick person's pace.
fn type_text(text: &str) {
    for (i, c) in text.chars().enumerate() {
        let vk = match c {
            'a'..='z' => c.to_ascii_uppercase() as u16,
            'A'..='Z' | '0'..='9' => c as u16,
            ' ' => 0x20,
            _ => continue,
        };
        if c.is_ascii_uppercase() {
            chord(&[0xA0], vk);
        } else {
            tap(vk);
        }
        wait(if i % 4 == 3 { 140 } else { 85 });
    }
}

fn mouse_button(down: bool) {
    let m = INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 { mi: MOUSEINPUT { dx: 0, dy: 0, mouseData: 0, dwFlags: if down { MOUSEEVENTF_LEFTDOWN } else { MOUSEEVENTF_LEFTUP }, time: 0, dwExtraInfo: 0 } },
    };
    unsafe {
        SendInput(1, &m, std::mem::size_of::<INPUT>() as i32);
    }
}

static AT: std::sync::Mutex<(f64, f64)> = std::sync::Mutex::new((960.0, 540.0));

/// The pointer glides there (eased), taking `ms` however busy the machine is: each move goes
/// where the pointer should be by now.
fn glide(x: f64, y: f64, ms: u64) {
    let (fx, fy) = *AT.lock().unwrap();
    let start = Instant::now();
    loop {
        let t = (start.elapsed().as_millis() as f64 / ms.max(1) as f64).min(1.0);
        let e = if t < 0.5 { 4.0 * t * t * t } else { 1.0 - (-2.0 * t + 2.0).powi(3) / 2.0 };
        unsafe {
            SetCursorPos((fx + (x - fx) * e).round() as i32, (fy + (y - fy) * e).round() as i32);
        }
        if t >= 1.0 {
            break;
        }
        wait(15);
    }
    *AT.lock().unwrap() = (x, y);
}

fn click() {
    mouse_button(true);
    wait(70);
    mouse_button(false);
}

/// A window of Cat Key's own, in screen pixels: x, y, width, height.
fn rect_of(app: &AppHandle, label: &str) -> Option<(f64, f64, f64, f64)> {
    let w = app.get_webview_window(label)?;
    let p = w.outer_position().ok()?;
    let s = w.outer_size().ok()?;
    Some((p.x as f64, p.y as f64, s.width as f64, s.height as f64))
}

fn shown(app: &AppHandle, label: &str) -> bool {
    app.get_webview_window(label).and_then(|w| w.is_visible().ok()).unwrap_or(false)
}

/// The visible top-level windows: handle, class and title.
fn windows() -> Vec<(HWND, String, String)> {
    unsafe extern "system" fn each(h: HWND, l: LPARAM) -> i32 {
        let out = &mut *(l as *mut Vec<(HWND, String, String)>);
        if IsWindowVisible(h) != 0 {
            let mut c = [0u16; 128];
            let n = GetClassNameW(h, c.as_mut_ptr(), 128) as usize;
            let mut t = [0u16; 256];
            let m = GetWindowTextW(h, t.as_mut_ptr(), 256) as usize;
            out.push((h, String::from_utf16_lossy(&c[..n]), String::from_utf16_lossy(&t[..m])));
        }
        1
    }
    let mut out = Vec::new();
    unsafe {
        EnumWindows(Some(each), &mut out as *mut Vec<(HWND, String, String)> as LPARAM);
    }
    out
}

/// The build's two Notepads: the one with words first, then the one to paste into.
fn notepads() -> Vec<HWND> {
    let mut pads: Vec<(HWND, String)> = windows().into_iter().filter(|(_, c, _)| c == "Notepad").map(|(h, _, t)| (h, t.to_lowercase())).collect();
    pads.sort_by_key(|(_, t)| !t.contains("words"));
    pads.into_iter().map(|(h, _)| h).collect()
}

fn rect(h: HWND) -> (f64, f64, f64, f64) {
    let mut r = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    unsafe {
        GetWindowRect(h, &mut r);
    }
    (r.left as f64, r.top as f64, (r.right - r.left) as f64, (r.bottom - r.top) as f64)
}

fn set_wall(app: &AppHandle, source: &str) {
    let s = source.to_string();
    crate::app::update_config(app, move |c| {
        c.settings.wallpaper.on = true;
        c.settings.wallpaper.source = s;
        true
    });
}

/// The taskbar's icons, left to right, then back: they rise in a wave under the pointer.
/// The Cat Taskbar's window is much deeper than the bar (room above for the icons to rise and
/// for its menus); the bar itself is its bottom 46 px with 5 px of air under it, so the pointer
/// slides along the bar's middle, 28 px up from the window's bottom.
fn wave(app: &AppHandle) {
    let Some((x, y, w, h)) = rect_of(app, "appdock") else { return };
    let sf = app.get_webview_window("appdock").and_then(|w| w.scale_factor().ok()).unwrap_or(1.0);
    let mid = y + h - 28.0 * sf;
    glide(x + w * 0.5, mid - 160.0 * sf, 500);
    glide(x + w * 0.12, mid, 700);
    glide(x + w * 0.88, mid, 3000);
    wait(300);
    glide(x + w * 0.3, mid, 2000);
    wait(400);
    glide(x + w * 0.5, mid - 260.0 * sf, 700);
}

/// The browser's windows (Chrome and Edge draw their own frames with this class), never one of
/// Cat Key's own.
fn browsers() -> Vec<HWND> {
    let me = std::process::id();
    windows()
        .into_iter()
        .filter(|(h, class, title)| {
            let mut pid = 0u32;
            unsafe {
                GetWindowThreadProcessId(*h, &mut pid);
            }
            class == "Chrome_WidgetWin_1" && !title.is_empty() && pid != me
        })
        .map(|(h, _, _)| h)
        .collect()
}

pub fn run(app: AppHandle) {
    tidy();
    // Everything up first: the island, the Cat Taskbar, the wallpaper.
    for _ in 0..60 {
        if shown(&app, "island") && shown(&app, "appdock") {
            break;
        }
        wait(500);
    }
    wait(3500);
    // The build machine's own console windows are no part of the film.
    for (h, class, title) in windows() {
        if class == "ConsoleWindowClass" || class == "CASCADIA_HOSTING_WINDOW_CLASS" || title.contains("GitHub") {
            crate::log(&format!("demo: hiding the build's {class} \"{title}\""));
            unsafe {
                ShowWindow(h, SW_HIDE);
            }
        }
    }
    // The two Notepads side by side, the one with words on the left.
    let pads = notepads();
    for (i, &h) in pads.iter().take(2).enumerate() {
        unsafe {
            SetWindowPos(h, std::ptr::null_mut(), if i == 0 { 140 } else { 1010 }, 170, 820, 520, SWP_NOZORDER);
        }
    }
    if let Some(&h) = pads.first() {
        unsafe {
            SetForegroundWindow(h);
        }
    }
    unsafe {
        SetCursorPos(960, 520);
    }
    wait(1500);
    mark("start: the desktop, the Cat Island on top, the Cat Taskbar below");

    // 1. The Cat Taskbar: the icons rise in a wave.
    mark("the pointer slides along the Cat Taskbar: the wave");
    wave(&app);
    wait(600);

    // 2. The island opens under the pointer.
    if let Some((x, y, w, _)) = rect_of(&app, "island") {
        mark("the pointer rests on the Cat Island: it opens");
        glide(x + w / 2.0, y + 14.0, 900);
        wait(2600);
        glide(960.0, 520.0, 700);
        wait(700);
    }

    // 3. Cat Spot with the Windows key: everything at a glance.
    mark("the Windows key on its own: Cat Spot");
    spot_up(&app);
    wait(2300);
    let items = crate::win::switch_windows();
    crate::log(&format!("demo: open windows {}", items.iter().map(|i| i.app.clone()).collect::<Vec<_>>().join(", ")));
    spot_away(&app);
    wait(700);

    // 4. Copy text: Cat Spot, its tool by search, a drag around the words, and paste.
    mark("Copy text: Cat Spot, then its tool by search");
    spot_up(&app);
    wait(800);
    tap(0x20);
    wait(250);
    type_text("copy");
    wait(900);
    tap(0x0D);
    // The drag once the picker is up (it dims the screen and says "Drag around what to capture").
    for _ in 0..200 {
        if shown(&app, "area") {
            break;
        }
        wait(50);
    }
    wait(700);
    if let Some(&h) = pads.first() {
        let (x, y, _, _) = rect(h);
        mark("the drag around the words");
        glide(x + 14.0, y + 62.0, 800);
        mouse_button(true);
        wait(120);
        glide(x + 800.0, y + 330.0, 1300);
        wait(150);
        mouse_button(false);
        // Until the words are read and on the clipboard.
        for _ in 0..160 {
            if !shown(&app, "area") {
                break;
            }
            wait(50);
        }
        wait(2200);
    }
    // The words on the clipboard before the paste.
    for _ in 0..300 {
        if crate::win::clipboard_text().map(|t| t.to_lowercase().contains("meow")).unwrap_or(false) {
            break;
        }
        wait(50);
    }
    if let Some(&h) = pads.get(1) {
        let (x, y, w, hgt) = rect(h);
        mark("into the other Notepad, and paste");
        glide(x + w / 2.0, y + hgt / 2.0, 900);
        click();
        wait(400);
        chord(&[0xA2], 0x56);
        wait(2400);
    }

    // 5. The browser with one key: the Windows key, then its number.
    mark("the Windows key, then a number: the pinned browser opens");
    glide(960.0, 540.0, 500);
    spot_up(&app);
    wait(1000);
    // The pinned apps come first (1 Edge, 2 File Explorer, 3 Chrome on the build's machine).
    let before = browsers().len();
    tap(0x33);
    // Chrome's first start on the build's machine is slow: wait for its window, hold, then close
    // it so it doesn't cover the rest.
    for _ in 0..300 {
        if browsers().len() > before {
            break;
        }
        wait(100);
    }
    mark("the browser is open");
    wait(3200);
    for h in browsers() {
        unsafe {
            PostMessageW(h, WM_CLOSE, 0, 0);
        }
    }
    wait(1200);

    // 6. The desktop and its living wallpapers.
    // (As Cat Spot's own Desktop button does it: a search for "desk" can land on a Settings page.)
    mark("the desktop: Cat Spot's Desktop tool");
    spot_up(&app);
    wait(1200);
    spot_away(&app);
    wait(250);
    crate::switcher::switch_do(app.clone(), "desktop".into());
    wait(1800);
    for src in ["art:moon", "art:crew", "art:squad", "art:cat"] {
        set_wall(&app, src);
        mark(&format!("wallpaper: {src}"));
        wait(3200);
    }

    // 7. The wave once more, and done.
    mark("the wave once more");
    wave(&app);
    wait(1500);
    mark("done");
}
