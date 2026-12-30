//! Liquid glass behind a window: what's behind it shows through, blurred and softly lit.
//! Windows: its own Acrylic material; a Mac: Liquid Glass on macOS 26 and later, the frosted
//! HUD material before. The page then paints only a light tint, a sheen and the edges.

use tauri::utils::config::WindowEffectsConfig;
use tauri::window::{Color, Effect, EffectState};
use tauri::WebviewWindow;

/// Are Windows' transparency effects on? Off, glass would be plain see-through: the pages
/// fall back to a nearly solid tint then.
pub fn available() -> bool {
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};
        let k: Vec<u16> = "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize\0".encode_utf16().collect();
        let n: Vec<u16> = "EnableTransparency\0".encode_utf16().collect();
        let mut v: u32 = 1;
        let mut size = 4u32;
        unsafe { RegGetValueW(HKEY_CURRENT_USER, k.as_ptr(), n.as_ptr(), RRF_RT_REG_DWORD, std::ptr::null_mut(), &mut v as *mut u32 as *mut _, &mut size) };
        v != 0
    }
    #[cfg(not(windows))]
    {
        true
    }
}

/// Glass behind this window, or (`on` false) none. `radius`: its corners (Mac).
/// Windows: its Acrylic backdrop. For a window that is never the active one (the island,
/// the taskbar: Acrylic would go flat there), `still` asks for the blur-behind accent
/// instead, which stays on whatever has the focus and follows the window's shape.
pub fn set(w: &WebviewWindow, on: bool, radius: f64, still: bool) -> bool {
    #[cfg(windows)]
    if still {
        let want = on && available();
        let ok = accent(w, want);
        return want && ok;
    }
    #[cfg(not(windows))]
    let _ = still;
    if !on {
        let _ = w.set_effects(None::<WindowEffectsConfig>);
        return false;
    }
    if !available() {
        let _ = w.set_effects(None::<WindowEffectsConfig>);
        return false;
    }
    let cfg = WindowEffectsConfig {
        effects: if cfg!(target_os = "macos") { vec![Effect::LiquidGlassRegular, Effect::HudWindow] } else { vec![Effect::Acrylic] },
        state: Some(EffectState::Active),
        radius: Some(radius),
        // Windows 10: a dark tint in the blur itself (Windows 11 ignores it; the page tints).
        color: Some(Color(14, 14, 20, 96)),
        interactive: false,
    };
    w.set_effects(cfg).is_ok()
}

/// Windows' frosted blur behind a window (the accent policy), with a dark tint; or off.
#[cfg(windows)]
pub fn accent(w: &WebviewWindow, on: bool) -> bool {
    use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
    #[repr(C)]
    struct Accent {
        state: u32,
        flags: u32,
        colour: u32,
        animation: u32,
    }
    #[repr(C)]
    struct Attr {
        attr: u32,
        data: *mut Accent,
        size: usize,
    }
    type Set = unsafe extern "system" fn(windows_sys::Win32::Foundation::HWND, *mut Attr) -> i32;
    let Ok(h) = w.hwnd() else { return false };
    unsafe {
        let user: Vec<u16> = "user32.dll\0".encode_utf16().collect();
        let Some(f) = GetProcAddress(GetModuleHandleW(user.as_ptr()), c"SetWindowCompositionAttribute".as_ptr() as *const u8) else { return false };
        let set: Set = std::mem::transmute(f);
        // 4: the blurred, frosted look, with a dark tint (alpha, blue, green, red); 0: off.
        let mut a = Accent { state: if on { 4 } else { 0 }, flags: 0, colour: 0x5A14_1210, animation: 0 };
        let mut d = Attr { attr: 19, data: &mut a, size: std::mem::size_of::<Accent>() };
        set(h.0 as _, &mut d) != 0
    }
}

/// A page asks for glass behind its own window. True when the glass is really there.
#[tauri::command]
pub fn glass_here(window: WebviewWindow, on: bool, radius: Option<f64>, still: Option<bool>) -> bool {
    let ok = set(&window, on, radius.unwrap_or(12.0), still.unwrap_or(false));
    static SAID: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if on && !SAID.swap(true, std::sync::atomic::Ordering::SeqCst) {
        crate::log(&format!("glass: behind {} ({})", window.label(), if ok { "on" } else { "Windows' transparency effects are off, so a solid tint instead" }));
    }
    ok
}

// ---------------------------------------------------------------------- live glass
// The island and the Cat Taskbar cut their windows to their outline, so Windows' own blur
// can't sit behind them (it fills the whole window box). They draw their glass themselves:
// they keep their own window out of screen capture, read the bit of screen just behind
// them a couple of dozen times a second, and blur and bend it in the page. The cost: while
// Liquid glass is on, they don't show in screenshots, recordings or screen sharing.

/// Keep this window out of screenshots, recordings and screen sharing (`on`), or not. Also
/// what lets it read the screen behind itself without seeing itself. True if Windows agreed.
#[tauri::command]
pub fn glass_hide_from_capture(window: WebviewWindow, on: bool) -> bool {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::SetWindowDisplayAffinity;
        let Ok(h) = window.hwnd() else { return false };
        // WDA_EXCLUDEFROMCAPTURE (Windows 10 2004 and later); WDA_NONE
        let ok = unsafe { SetWindowDisplayAffinity(h.0 as _, if on { 0x11 } else { 0 }) } != 0;
        static SAID: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
        if on && !SAID.swap(true, std::sync::atomic::Ordering::SeqCst) {
            crate::log(&format!("glass: {} reads the screen behind it ({})", window.label(), if ok { "kept out of capture" } else { "Windows refused: smoky glass instead" }));
        }
        ok
    }
    #[cfg(not(windows))]
    {
        let _ = (window, on);
        false
    }
}

/// The screen just behind a part of this window, at half size: `x`, `y`, `w`, `h` in the
/// page's pixels from the window's top-left corner. Answers 8 bytes (width and height,
/// little-endian) and then the pixels, red, green, blue and alpha.
#[tauri::command]
pub async fn glass_grab(window: WebviewWindow, x: f64, y: f64, w: f64, h: f64) -> tauri::ipc::Response {
    #[cfg(windows)]
    {
        let sf = window.scale_factor().unwrap_or(1.0);
        let Ok(at) = window.inner_position() else { return tauri::ipc::Response::new(vec![0; 8]) };
        let px = at.x + (x * sf).round() as i32;
        let py = at.y + (y * sf).round() as i32;
        let pw = ((w * sf).round() as i32).clamp(2, 4096) & !1;
        let ph = ((h * sf).round() as i32).clamp(2, 2048) & !1;
        tauri::ipc::Response::new(grab(px, py, pw, ph))
    }
    #[cfg(not(windows))]
    {
        let _ = (window, x, y, w, h);
        tauri::ipc::Response::new(vec![0; 8])
    }
}

/// The screen in a rectangle (physical pixels on the whole desktop), as blue, green, red and
/// a spare byte per pixel, top row first.
#[cfg(windows)]
pub fn screen_bgra(px: i32, py: i32, pw: i32, ph: i32) -> Option<Vec<u8>> {
    use windows_sys::Win32::Graphics::Gdi::{
        BitBlt, CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetDC, ReleaseDC, SelectObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB,
        DIB_RGB_COLORS, SRCCOPY,
    };
    if pw < 1 || ph < 1 {
        return None;
    }
    unsafe {
        let screen = GetDC(std::ptr::null_mut());
        if screen.is_null() {
            return None;
        }
        let mem = CreateCompatibleDC(screen);
        let mut bmi: BITMAPINFO = std::mem::zeroed();
        bmi.bmiHeader = BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: pw,
            biHeight: -ph,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            ..std::mem::zeroed()
        };
        let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
        let dib = CreateDIBSection(mem, &bmi, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0);
        if dib.is_null() || bits.is_null() {
            DeleteDC(mem);
            ReleaseDC(std::ptr::null_mut(), screen);
            return None;
        }
        let old = SelectObject(mem, dib);
        // With the windows drawn in layers (CAPTUREBLT): what's on the screen, as you see it.
        BitBlt(mem, 0, 0, pw, ph, screen, px, py, SRCCOPY | windows_sys::Win32::Graphics::Gdi::CAPTUREBLT);
        let out = std::slice::from_raw_parts(bits as *const u8, (pw * ph * 4) as usize).to_vec();
        SelectObject(mem, old);
        DeleteObject(dib);
        DeleteDC(mem);
        ReleaseDC(std::ptr::null_mut(), screen);
        Some(out)
    }
}

#[cfg(windows)]
fn grab(px: i32, py: i32, pw: i32, ph: i32) -> Vec<u8> {
    use windows_sys::Win32::Graphics::Gdi::{
        BitBlt, CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetDC, ReleaseDC, SelectObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB,
        DIB_RGB_COLORS, SRCCOPY,
    };
    let (ow, oh) = (pw / 2, ph / 2);
    let mut out = Vec::with_capacity(8 + (ow * oh * 4) as usize);
    out.extend_from_slice(&(ow as u32).to_le_bytes());
    out.extend_from_slice(&(oh as u32).to_le_bytes());
    unsafe {
        let screen = GetDC(std::ptr::null_mut());
        if screen.is_null() {
            return vec![0; 8];
        }
        let mem = CreateCompatibleDC(screen);
        let mut bmi: BITMAPINFO = std::mem::zeroed();
        bmi.bmiHeader = BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: pw,
            biHeight: -ph,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            ..std::mem::zeroed()
        };
        let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
        let dib = CreateDIBSection(mem, &bmi, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0);
        if dib.is_null() || bits.is_null() {
            DeleteDC(mem);
            ReleaseDC(std::ptr::null_mut(), screen);
            return vec![0; 8];
        }
        let old = SelectObject(mem, dib);
        BitBlt(mem, 0, 0, pw, ph, screen, px, py, SRCCOPY);
        let src = std::slice::from_raw_parts(bits as *const u8, (pw * ph * 4) as usize);
        // Half size: each pixel the average of four (blue, green, red in; red, green, blue out).
        let row = (pw * 4) as usize;
        for y in 0..oh as usize {
            for x in 0..ow as usize {
                let i = (2 * y) * row + (2 * x) * 4;
                let j = i + row;
                for c in [2usize, 1, 0] {
                    let s = src[i + c] as u32 + src[i + 4 + c] as u32 + src[j + c] as u32 + src[j + 4 + c] as u32;
                    out.push((s / 4) as u8);
                }
                out.push(255);
            }
        }
        SelectObject(mem, old);
        DeleteObject(dib);
        DeleteDC(mem);
        ReleaseDC(std::ptr::null_mut(), screen);
    }
    out
}
