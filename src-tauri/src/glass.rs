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
