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
pub fn set(w: &WebviewWindow, on: bool, radius: f64) -> bool {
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

/// A page asks for glass behind its own window. True when the glass is really there.
#[tauri::command]
pub fn glass_here(window: WebviewWindow, on: bool, radius: Option<f64>) -> bool {
    let ok = set(&window, on, radius.unwrap_or(12.0));
    static SAID: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if on && !SAID.swap(true, std::sync::atomic::Ordering::SeqCst) {
        crate::log(&format!("glass: behind {} ({})", window.label(), if ok { "on" } else { "Windows' transparency effects are off, so a solid tint instead" }));
    }
    ok
}
