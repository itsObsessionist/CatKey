//! Linux: the screen, the `cg` module on Linux (P-151). Screenshots of the screen or an area: on X11 read
//! straight from the screen; on Wayland through the desktop's own screenshot program (GNOME's, KDE's
//! Spectacle or grim), which is the only way a Wayland desktop lets an app see the screen. Screen
//! recording comes to Linux later. Keys to other apps (paste) go through Cat Key's own keyboard.
#![allow(dead_code)]
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub const NEEDS_PERMISSION: &str = "Linux didn't let Cat Key see the screen. On Wayland, Cat Key uses your desktop's own screenshot program: install gnome-screenshot, Spectacle or grim.";

pub fn can_record() -> bool {
    true
}
pub fn ask_to_record() -> bool {
    true
}
pub fn open_record_settings() {}

/// A picture as RGB pixels.
struct Pic {
    w: u32,
    h: u32,
    rgb: Vec<u8>,
}

fn from_x11(area: Option<(i32, i32, i32, i32)>) -> Option<Pic> {
    use x11rb::connection::Connection;
    use x11rb::protocol::xproto::{ConnectionExt, ImageFormat};
    if crate::win::wayland() {
        return None;
    }
    let (c, n) = x11rb::connect(None).ok()?;
    let screen = c.setup().roots.get(n)?;
    let (x, y, w, h) = match area {
        Some(a) => a,
        None => {
            // The monitor under the pointer.
            let (px, py) = crate::win::pointer().unwrap_or((0.0, 0.0));
            let s = crate::win::screen_at(px, py)?;
            (s.full.x as i32, s.full.y as i32, s.full.w as i32, s.full.h as i32)
        }
    };
    let (w, h) = (w.max(1) as u16, h.max(1) as u16);
    let img = c.get_image(ImageFormat::Z_PIXMAP, screen.root, x as i16, y as i16, w, h, !0).ok()?.reply().ok()?;
    let bpp = img.data.len() / (w as usize * h as usize);
    if bpp < 3 {
        return None;
    }
    let mut rgb = Vec::with_capacity(w as usize * h as usize * 3);
    for p in img.data.chunks_exact(bpp) {
        rgb.extend_from_slice(&[p[2], p[1], p[0]]);
    }
    Some(Pic { w: w as u32, h: h as u32, rgb })
}

/// The desktop's own screenshot program (Wayland), to a PNG.
fn from_tool() -> Option<Pic> {
    let tmp: PathBuf = std::env::temp_dir().join(format!("catkey-shot-{}.png", std::process::id()));
    let t = tmp.to_string_lossy().to_string();
    let tries: [(&str, Vec<&str>); 3] = [("grim", vec![&t]), ("gnome-screenshot", vec!["-f", &t]), ("spectacle", vec!["-b", "-n", "-f", "-o", &t])];
    for (cmd, args) in tries {
        let ok = Command::new(cmd).args(&args).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status().map(|s| s.success()).unwrap_or(false);
        if ok && tmp.is_file() {
            let pic = read_png(&tmp);
            let _ = std::fs::remove_file(&tmp);
            if pic.is_some() {
                return pic;
            }
        }
    }
    None
}

fn read_png(p: &Path) -> Option<Pic> {
    let dec = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(p).ok()?));
    let mut r = dec.read_info().ok()?;
    let mut buf = vec![0; r.output_buffer_size()];
    let info = r.next_frame(&mut buf).ok()?;
    let (w, h) = (info.width, info.height);
    let bytes = &buf[..info.buffer_size()];
    let ch = match info.color_type {
        png::ColorType::Rgba => 4,
        png::ColorType::Rgb => 3,
        _ => return None,
    };
    let mut rgb = Vec::with_capacity((w * h * 3) as usize);
    for p in bytes.chunks_exact(ch) {
        rgb.extend_from_slice(&p[..3]);
    }
    Some(Pic { w, h, rgb })
}

fn crop(p: Pic, (x, y, w, h): (i32, i32, i32, i32)) -> Pic {
    let (x, y) = (x.max(0) as u32, y.max(0) as u32);
    let w = (w.max(1) as u32).min(p.w.saturating_sub(x)).max(1);
    let h = (h.max(1) as u32).min(p.h.saturating_sub(y)).max(1);
    let mut rgb = Vec::with_capacity((w * h * 3) as usize);
    for row in y..y + h {
        let at = ((row * p.w + x) * 3) as usize;
        rgb.extend_from_slice(&p.rgb[at..at + (w * 3) as usize]);
    }
    Pic { w, h, rgb }
}

fn save_jpeg(p: &Pic, out: &Path, max_w: u32, quality: u8) -> Result<(u32, u32), String> {
    let (w, h) = if p.w > max_w { (max_w, (p.h as u64 * max_w as u64 / p.w as u64).max(1) as u32) } else { (p.w, p.h) };
    let small: Vec<u8> = if (w, h) == (p.w, p.h) {
        p.rgb.clone()
    } else {
        let mut v = Vec::with_capacity((w * h * 3) as usize);
        for y in 0..h {
            for x in 0..w {
                let (sx, sy) = (x * p.w / w, y * p.h / h);
                let i = ((sy * p.w + sx) * 3) as usize;
                v.extend_from_slice(&p.rgb[i..i + 3]);
            }
        }
        v
    };
    let enc = jpeg_encoder::Encoder::new_file(out, quality.clamp(30, 100)).map_err(|e| e.to_string())?;
    enc.encode(&small, w as u16, h as u16, jpeg_encoder::ColorType::Rgb).map_err(|e| e.to_string())?;
    Ok((w, h))
}

pub fn screenshot(out: &Path, max_w: u32, quality: u8) -> Result<(u32, u32), String> {
    screenshot_area(out, max_w, quality, None)
}

/// The screen under the pointer, or an area of it (x, y, w, h in the screen's pixels), as a JPEG.
pub fn screenshot_area(out: &Path, max_w: u32, quality: u8, area: Option<(i32, i32, i32, i32)>) -> Result<(u32, u32), String> {
    let pic = match from_x11(area) {
        Some(p) => p,
        None => {
            let whole = from_tool().ok_or(NEEDS_PERMISSION)?;
            match area {
                Some(a) => crop(whole, a),
                None => whole,
            }
        }
    };
    save_jpeg(&pic, out, max_w, quality)
}

pub fn shrink_picture(src: &Path, out: &Path, max_w: u32, quality: u8) -> Result<(u32, u32), String> {
    let p = read_png(src).ok_or("Not a picture Cat Key reads.")?;
    save_jpeg(&p, out, max_w, quality)
}

/// The text in a picture, by Tesseract (the open text reader most Linux systems offer as a package).
pub fn read_text(picture: &Path) -> Result<String, String> {
    let o = Command::new("tesseract").arg(picture).arg("-").args(["--psm", "6"]).stdin(Stdio::null()).stderr(Stdio::null()).output();
    match o {
        Ok(o) if o.status.success() => Ok(String::from_utf8_lossy(&o.stdout).trim().to_string()),
        Ok(_) => Err("Tesseract couldn't read that.".into()),
        Err(_) => Err("To copy text off the screen, install Tesseract (the package tesseract-ocr, or tesseract) and try again.".into()),
    }
}

/// Copy text on Linux: the area read straight off the screen, made bigger the way the Windows reader
/// wants it (three times for a line, twice for a few lines), saved without loss, and read by
/// Tesseract; in grey with the contrast stretched, then turned inside out, when nothing came back.
pub fn read_area(area: (i32, i32, i32, i32)) -> Result<String, String> {
    let pic = from_x11(Some(area)).or_else(|| from_tool().map(|p| crop(p, area))).ok_or(NEEDS_PERMISSION)?;
    let (w, h) = (pic.w as usize, pic.h as usize);
    let mut bgra = Vec::with_capacity(w * h * 4);
    for p in pic.rgb.chunks_exact(3) {
        bgra.extend_from_slice(&[p[2], p[1], p[0], 255]);
    }
    let scale = catkey_core::ocrprep::scale_for(w, h, 8000);
    let tmp = std::env::temp_dir().join(format!("catkey-read-{}.png", std::process::id()));
    let mut last = Err("Tesseract couldn't read that.".to_string());
    for attempt in 0..3u8 {
        let (px, pw, ph) = catkey_core::ocrprep::prepare(&bgra, w, h, scale, attempt);
        let mut rgb = Vec::with_capacity(pw * ph * 3);
        for p in px.chunks_exact(4) {
            rgb.extend_from_slice(&[p[2], p[1], p[0]]);
        }
        write_png(&tmp, pw as u32, ph as u32, &rgb)?;
        // One line of text reads best as one line.
        let psm = if (h as f64) < 60.0 { "7" } else { "6" };
        let o = Command::new("tesseract").arg(&tmp).arg("-").args(["--psm", psm]).stdin(Stdio::null()).stderr(Stdio::null()).output();
        last = match o {
            Ok(o) if o.status.success() => Ok(String::from_utf8_lossy(&o.stdout).trim().to_string()),
            Ok(_) => Err("Tesseract couldn't read that.".into()),
            Err(_) => {
                let _ = std::fs::remove_file(&tmp);
                return Err("To copy text off the screen, allow the text reader in Cat Key → Permissions (it installs Tesseract).".into());
            }
        };
        if matches!(&last, Ok(t) if !t.is_empty()) {
            crate::log(&format!("ocr: read {w}x{h} at {},{}: {} characters ({scale}x, try {})", area.0, area.1, last.as_ref().map(|t| t.chars().count()).unwrap_or(0), attempt + 1));
            break;
        }
    }
    let _ = std::fs::remove_file(&tmp);
    last
}

fn write_png(out: &Path, w: u32, h: u32, rgb: &[u8]) -> Result<(), String> {
    let f = std::fs::File::create(out).map_err(|e| e.to_string())?;
    let mut enc = png::Encoder::new(std::io::BufWriter::new(f), w, h);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    let mut wr = enc.write_header().map_err(|e| e.to_string())?;
    wr.write_image_data(rgb).map_err(|e| e.to_string())
}

// ------------------------------------------------------------------ recording (later on Linux)

/// Why the microphone didn't come on.
pub struct MicError {
    pub blocked: bool,
    pub text: String,
}

pub fn mic_privacy_blocked() -> Option<String> {
    None
}

pub struct Recording {
    pub mic_note: Option<String>,
    pub mic_blocked: bool,
}

pub struct RecDone {
    pub w: u32,
    pub h: u32,
    pub secs: f64,
    pub frames: Vec<String>,
}

pub fn record_start(_out: &Path, _frames_dir: &Path, _max_secs: u64, _want_mic: bool, _want_sys: bool, _area: Option<(i32, i32, i32, i32)>) -> Result<Recording, String> {
    Err("Screen recording comes to Linux later.".into())
}

impl Recording {
    pub fn set_paused(&self, _on: bool) -> bool {
        false
    }
    pub fn system_on(&self) -> bool {
        false
    }
    pub fn can_switch_system(&self) -> bool {
        false
    }
    pub fn set_system(&self, _on: bool) -> Result<(), MicError> {
        Err(MicError { blocked: false, text: "Not on Linux yet.".into() })
    }
    pub fn mic_on(&self) -> bool {
        false
    }
    pub fn can_switch_mic(&self) -> bool {
        false
    }
    pub fn level(&self) -> u8 {
        0
    }
    pub fn set_mic(&self, _on: bool) -> Result<(), MicError> {
        Err(MicError { blocked: false, text: "Not on Linux yet.".into() })
    }
    pub fn stop(self) -> Result<RecDone, String> {
        Err("Screen recording comes to Linux later.".into())
    }
}

// ------------------------------------------------------------------ the app in front, and keys to it

pub fn front_bundle() -> String {
    crate::win::front_app().map(|(e, _)| e).unwrap_or_default()
}
pub fn front_id() -> Option<String> {
    crate::win::front_app().map(|(e, _)| e)
}
pub fn activate(_bundle: &str) -> bool {
    false
}

/// Keys to the app in front, on Cat Key's own keyboard ("ctrl", "shift", "alt", "super" and a key).
pub fn press(mods: &[&str], k: &str) {
    crate::hook::press(mods, k);
}

pub fn paste() {
    press(&["ctrl"], "v");
}

pub fn float_above_all(_app: &tauri::AppHandle, w: &tauri::WebviewWindow, _level: isize) {
    let _ = w.set_always_on_top(true);
}

pub fn claude_recent() -> Vec<(String, String)> {
    Vec::new()
}

/// A program on the PATH (the text reader, a screenshot tool).
pub fn on_path(name: &str) -> bool {
    std::env::var_os("PATH").map(|p| std::env::split_paths(&p).any(|d| d.join(name).is_file())).unwrap_or(false)
}

/// Copy text's reader (Tesseract) is installed.
pub fn reader_present() -> bool {
    on_path("tesseract")
}

/// Install Tesseract with the system's own installer: the desktop asks for the password first.
pub fn install_reader() -> bool {
    let how: &[&str] = if on_path("apt-get") {
        &["apt-get", "install", "-y", "tesseract-ocr"]
    } else if on_path("dnf") {
        &["dnf", "install", "-y", "tesseract"]
    } else if on_path("pacman") {
        &["pacman", "-S", "--noconfirm", "--needed", "tesseract", "tesseract-data-eng"]
    } else if on_path("zypper") {
        &["zypper", "--non-interactive", "install", "tesseract-ocr", "tesseract-ocr-traineddata-english"]
    } else {
        crate::log("ocr: no installer found for the text reader; install Tesseract from your software store");
        return false;
    };
    let ok = std::process::Command::new("pkexec").args(how).status().map(|s| s.success()).unwrap_or(false);
    crate::log(&format!("ocr: installing the text reader ({}): {}", how[0], if ok { "done" } else { "not done" }));
    ok && reader_present()
}
