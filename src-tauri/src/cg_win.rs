//! CatGPT on Windows: screenshots of the screen under the pointer (GDI, saved as small
//! JPEGs), very light screen recordings (Media Foundation's H.264 encoder at a low frame
//! rate and bitrate, so text stays sharp and files stay tiny), the AI apps' windows, and
//! the keys that paste into them.

use std::mem::{size_of, zeroed};
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::Graphics::Gdi::{
    BitBlt, CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetDC, ReleaseDC, SelectObject, SetBrushOrgEx, SetStretchBltMode,
    StretchBlt, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, CAPTUREBLT, DIB_RGB_COLORS, HALFTONE, HDC, SRCCOPY,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    DrawIconEx, GetCursorInfo, GetForegroundWindow, GetIconInfo, GetWindowThreadProcessId, CURSORINFO, CURSOR_SHOWING, DI_NORMAL, ICONINFO,
};

/// A screen rectangle in physical pixels.
#[derive(Clone, Copy, Debug)]
pub struct Area {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

/// The whole screen the pointer is on.
pub fn screen_under_pointer() -> Option<Area> {
    let (px, py) = crate::win::pointer()?;
    let s = crate::win::screen_at(px, py)?;
    Some(Area { x: s.full.x as i32, y: s.full.y as i32, w: s.full.w as i32, h: s.full.h as i32 })
}

/// Width and height after fitting into `max_w` (even numbers: the video encoder wants them).
fn fit(a: Area, max_w: i32) -> (i32, i32) {
    let (w, h) = if a.w > max_w { (max_w, (a.h as f64 * max_w as f64 / a.w as f64).round() as i32) } else { (a.w, a.h) };
    ((w / 2 * 2).max(2), (h / 2 * 2).max(2))
}

/// A bitmap the screen is copied into, scaled to (tw, th), top row first, BGRA.
struct Grab {
    screen: HDC,
    mem: HDC,
    dib: *mut core::ffi::c_void,
    old: *mut core::ffi::c_void,
    bits: *mut u8,
    tw: i32,
    th: i32,
    /// For a recording: no CAPTUREBLT (Windows' compositor already gives every window, and
    /// CAPTUREBLT is slow) and no alpha pass (the video encoder doesn't read it).
    live: bool,
}

impl Grab {
    unsafe fn new(tw: i32, th: i32) -> Option<Grab> {
        let screen = GetDC(std::ptr::null_mut());
        if screen.is_null() {
            return None;
        }
        let mem = CreateCompatibleDC(screen);
        let mut bmi: BITMAPINFO = zeroed();
        bmi.bmiHeader = BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: tw,
            biHeight: -th,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            ..zeroed()
        };
        let mut bits: *mut core::ffi::c_void = std::ptr::null_mut();
        let dib = CreateDIBSection(mem, &bmi, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0);
        if dib.is_null() || bits.is_null() {
            DeleteDC(mem);
            ReleaseDC(std::ptr::null_mut(), screen);
            return None;
        }
        let old = SelectObject(mem, dib);
        SetStretchBltMode(mem, HALFTONE);
        SetBrushOrgEx(mem, 0, 0, std::ptr::null_mut());
        Some(Grab { screen, mem, dib, old, bits: bits as *mut u8, tw, th, live: false })
    }

    /// Copy the area in (scaled when needed), with the pointer drawn on top.
    unsafe fn take(&self, a: Area) -> bool {
        let rop = if self.live { SRCCOPY } else { SRCCOPY | CAPTUREBLT };
        let ok = if a.w == self.tw && a.h == self.th {
            BitBlt(self.mem, 0, 0, self.tw, self.th, self.screen, a.x, a.y, rop)
        } else {
            StretchBlt(self.mem, 0, 0, self.tw, self.th, self.screen, a.x, a.y, a.w, a.h, rop)
        };
        if ok == 0 {
            return false;
        }
        self.cursor(a);
        if self.live {
            return true;
        }
        // GDI leaves the alpha byte at 0: make every pixel opaque.
        let px = std::slice::from_raw_parts_mut(self.bits, (self.tw * self.th * 4) as usize);
        for p in px.chunks_exact_mut(4) {
            p[3] = 255;
        }
        true
    }

    unsafe fn cursor(&self, a: Area) {
        let mut ci: CURSORINFO = zeroed();
        ci.cbSize = size_of::<CURSORINFO>() as u32;
        if GetCursorInfo(&mut ci) == 0 || ci.flags & CURSOR_SHOWING == 0 || ci.hCursor.is_null() {
            return;
        }
        let mut ii: ICONINFO = zeroed();
        let (hx, hy) = if GetIconInfo(ci.hCursor, &mut ii) != 0 {
            if !ii.hbmMask.is_null() {
                DeleteObject(ii.hbmMask);
            }
            if !ii.hbmColor.is_null() {
                DeleteObject(ii.hbmColor);
            }
            (ii.xHotspot as i32, ii.yHotspot as i32)
        } else {
            (0, 0)
        };
        let k = self.tw as f64 / a.w as f64;
        let x = ((ci.ptScreenPos.x - a.x - hx) as f64 * k).round() as i32;
        let y = ((ci.ptScreenPos.y - a.y - hy) as f64 * k).round() as i32;
        let size = (32.0 * k.max(0.6)).round() as i32;
        DrawIconEx(self.mem, x, y, ci.hCursor, size, size, 0, std::ptr::null_mut(), DI_NORMAL);
    }

    fn pixels(&self) -> &[u8] {
        unsafe { std::slice::from_raw_parts(self.bits, (self.tw * self.th * 4) as usize) }
    }
}

impl Drop for Grab {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.mem, self.old);
            DeleteObject(self.dib);
            DeleteDC(self.mem);
            ReleaseDC(std::ptr::null_mut(), self.screen);
        }
    }
}

fn save_jpeg(path: &Path, bgra: &[u8], w: i32, h: i32, quality: u8) -> Result<(), String> {
    let enc = jpeg_encoder::Encoder::new_file(path, quality).map_err(|e| e.to_string())?;
    enc.encode(bgra, w as u16, h as u16, jpeg_encoder::ColorType::Bgra).map_err(|e| e.to_string())
}

/// A picture of the screen under the pointer, as a small JPEG. Returns (width, height).
pub fn screenshot(out: &Path, max_w: i32, quality: u8) -> Result<(u32, u32), String> {
    screenshot_area(out, max_w, quality, None)
}

/// The screen under the pointer, or just an area of it (x, y, w, h in physical pixels on the
/// whole desktop), as a small JPEG.
pub fn screenshot_area(out: &Path, max_w: i32, quality: u8, area: Option<(i32, i32, i32, i32)>) -> Result<(u32, u32), String> {
    let a = match area {
        Some((x, y, w, h)) => Area { x, y, w: w.max(2), h: h.max(2) },
        None => screen_under_pointer().ok_or("No screen found under the pointer.")?,
    };
    let (tw, th) = fit(a, max_w);
    unsafe {
        let g = Grab::new(tw, th).ok_or("Windows didn't give Cat Key the screen.")?;
        if !g.take(a) {
            return Err("Windows didn't give Cat Key the screen.".into());
        }
        save_jpeg(out, g.pixels(), tw, th, quality)?;
    }
    Ok((tw as u32, th as u32))
}

// ------------------------------------------------------------------ light screen recording

/// A recording that's running: stop it to get the file.
pub struct Recording {
    stop: Arc<AtomicBool>,
    job: std::thread::JoinHandle<Result<RecDone, String>>,
    /// Why the microphone didn't come on, when it was asked for at the start.
    pub mic_note: Option<String>,
    /// Windows' privacy settings kept the microphone away (show the way to let it in).
    pub mic_blocked: bool,
    /// The microphone is on in the recording right now.
    mic_on: Arc<AtomicBool>,
    /// Hands the recording a microphone (Some) or takes it away (None), part way through.
    mic_tx: std::sync::mpsc::Sender<Option<mic::Mic>>,
    /// How loud the microphone is right now, 0–100.
    level: Arc<AtomicU8>,
    /// The video has a sound track (so the microphone can join part way).
    audio: Arc<AtomicBool>,
    /// Paused: nothing is added to the video until it's taken off again.
    paused: Arc<AtomicBool>,
    /// The computer's own sound is in the recording right now, and how to hand it in or out.
    sys_on: Arc<AtomicBool>,
    sys_tx: std::sync::mpsc::Sender<Option<mic::Mic>>,
}

/// Why the microphone didn't come on.
pub struct MicError {
    /// Windows' privacy settings said no: the way to fix it is in Settings.
    pub blocked: bool,
    pub text: String,
}

/// The sound track's rate: the microphone is brought to it, whatever it gives.
const ARATE: u32 = 48_000;

// ------------------------------------------------------------------ the microphone

/// The microphone, on a thread of its own (Windows' audio wants its own kind of thread):
/// mono 16-bit sound at 44.1 or 48 kHz, in pieces, down a channel.
mod mic {
    use rodio::cpal;
    use rodio::cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc::{channel, Receiver};
    use std::sync::Arc;
    use std::time::Duration;

    pub struct Mic {
        pub rx: Receiver<Vec<i16>>,
        stop: Arc<AtomicBool>,
    }

    impl Drop for Mic {
        fn drop(&mut self) {
            self.stop.store(true, Ordering::SeqCst);
        }
    }

    /// From the device's rate to 44.1 or 48 kHz, in a straight line between samples.
    struct Resample {
        step: f64,
        pos: f64,
        buf: Vec<f32>,
    }

    impl Resample {
        fn run(&mut self, input: &[f32]) -> Vec<i16> {
            let to16 = |v: f32| (v.clamp(-1.0, 1.0) * 32767.0) as i16;
            if (self.step - 1.0).abs() < 1e-9 {
                return input.iter().map(|&v| to16(v)).collect();
            }
            self.buf.extend_from_slice(input);
            let mut out = Vec::with_capacity((input.len() as f64 / self.step) as usize + 2);
            while self.pos + 1.0 < self.buf.len() as f64 {
                let i = self.pos as usize;
                let f = (self.pos - i as f64) as f32;
                out.push(to16(self.buf[i] * (1.0 - f) + self.buf[i + 1] * f));
                self.pos += self.step;
            }
            let used = (self.pos as usize).min(self.buf.len());
            self.buf.drain(..used);
            self.pos -= used as f64;
            out
        }
    }

    /// Open the microphone, its sound brought to `out_rate`.
    pub fn open(out_rate: u32) -> Result<Mic, super::MicError> {
        open_dev(out_rate, false)
    }

    /// The computer's own sound: what plays through the speakers or headphones right now
    /// (Windows' "loopback" on the default output), brought to `out_rate`. Windows asks
    /// nothing for it.
    pub fn open_system(out_rate: u32) -> Result<Mic, super::MicError> {
        open_dev(out_rate, true)
    }

    fn open_dev(out_rate: u32, system: bool) -> Result<Mic, super::MicError> {
        if !system {
            if let Some(why) = privacy_blocked() {
                return Err(super::MicError { blocked: true, text: why });
            }
        }
        let (tx_ready, rx_ready) = channel::<Result<u32, String>>();
        let (tx, rx) = channel::<Vec<i16>>();
        let stop = Arc::new(AtomicBool::new(false));
        let stop2 = stop.clone();
        std::thread::Builder::new()
            .name(if system { "catgpt-system-sound".into() } else { "catgpt-mic".into() })
            .spawn(move || {
                let host = cpal::default_host();
                let dev = if system { host.default_output_device() } else { host.default_input_device() };
                let Some(dev) = dev else {
                    let _ = tx_ready.send(Err(if system { "No speakers or headphones are set up to play sound.".into() } else { "No microphone is plugged in or switched on.".into() }));
                    return;
                };
                // The output's own format: reading it back is how the computer's sound is heard.
                let cfg = match if system { dev.default_output_config() } else { dev.default_input_config() } {
                    Ok(c) => c,
                    Err(e) => {
                        let _ = tx_ready.send(Err(blocked(&e.to_string())));
                        return;
                    }
                };
                let rate = cfg.sample_rate().0;
                let ch = cfg.channels().max(1) as usize;
                let mut rs = Resample { step: rate as f64 / out_rate as f64, pos: 0.0, buf: Vec::new() };
                let mut send = move |mono: Vec<f32>| {
                    let v = rs.run(&mono);
                    if !v.is_empty() {
                        let _ = tx.send(v);
                    }
                };
                let err = |e: cpal::StreamError| crate::log(&format!("microphone: {e}"));
                let conf: cpal::StreamConfig = cfg.clone().into();
                let stream = match cfg.sample_format() {
                    cpal::SampleFormat::F32 => dev.build_input_stream(&conf, move |d: &[f32], _: &cpal::InputCallbackInfo| send(d.chunks(ch).map(|f| f.iter().sum::<f32>() / ch as f32).collect()), err, None),
                    cpal::SampleFormat::I16 => dev.build_input_stream(&conf, move |d: &[i16], _: &cpal::InputCallbackInfo| send(d.chunks(ch).map(|f| f.iter().map(|&v| v as f32 / 32768.0).sum::<f32>() / ch as f32).collect()), err, None),
                    cpal::SampleFormat::U16 => dev.build_input_stream(&conf, move |d: &[u16], _: &cpal::InputCallbackInfo| send(d.chunks(ch).map(|f| f.iter().map(|&v| (v as f32 - 32768.0) / 32768.0).sum::<f32>() / ch as f32).collect()), err, None),
                    cpal::SampleFormat::I32 => dev.build_input_stream(&conf, move |d: &[i32], _: &cpal::InputCallbackInfo| send(d.chunks(ch).map(|f| f.iter().map(|&v| v as f32 / 2_147_483_648.0).sum::<f32>() / ch as f32).collect()), err, None),
                    other => {
                        let _ = tx_ready.send(Err(format!("The microphone gives sound Cat Key can't read ({other:?}).")));
                        return;
                    }
                };
                let stream = match stream {
                    Ok(s) => s,
                    Err(e) => {
                        let _ = tx_ready.send(Err(blocked(&e.to_string())));
                        return;
                    }
                };
                if let Err(e) = stream.play() {
                    let _ = tx_ready.send(Err(blocked(&e.to_string())));
                    return;
                }
                let _ = tx_ready.send(Ok(out_rate));
                while !stop2.load(Ordering::SeqCst) {
                    std::thread::sleep(Duration::from_millis(50));
                }
                drop(stream);
            })
            .map_err(|e| super::MicError { blocked: false, text: e.to_string() })?;
        let fail = |text: String| super::MicError { blocked: text == BLOCKED, text };
        match rx_ready.recv_timeout(Duration::from_secs(4)) {
            Ok(Ok(_)) => Ok(Mic { rx, stop }),
            Ok(Err(e)) => Err(fail(e)),
            Err(_) => {
                stop.store(true, Ordering::SeqCst);
                Err(fail("The microphone didn't answer.".into()))
            }
        }
    }

    pub const BLOCKED: &str = "Windows is keeping the microphone from apps like Cat Key. Turn on “Let desktop apps access your microphone” in Settings → Privacy & security → Microphone.";

    /// Windows' privacy switch for the microphone says no as "access denied".
    fn blocked(e: &str) -> String {
        let low = e.to_lowercase();
        if low.contains("denied") || low.contains("0x80070005") || low.contains("access") {
            BLOCKED.into()
        } else {
            format!("The microphone didn't start ({e}).")
        }
    }

    /// Windows' microphone privacy switches, read before asking (asking while they're off
    /// can hang a while): microphone access for the PC or for you, and for desktop apps.
    pub fn privacy_blocked() -> Option<String> {
        use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ};
        const BASE: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\CapabilityAccessManager\\ConsentStore\\microphone";
        let denied = |root: HKEY, sub: &str| -> bool {
            let key = crate::win::wide(sub);
            let name = crate::win::wide("Value");
            let mut buf = [0u16; 32];
            let mut size = (buf.len() * 2) as u32;
            let r = unsafe { RegGetValueW(root, key.as_ptr(), name.as_ptr(), RRF_RT_REG_SZ, std::ptr::null_mut(), buf.as_mut_ptr() as *mut _, &mut size) };
            if r != 0 {
                return false;
            }
            let n = buf.iter().position(|c| *c == 0).unwrap_or(buf.len());
            String::from_utf16_lossy(&buf[..n]).eq_ignore_ascii_case("deny")
        };
        if denied(HKEY_LOCAL_MACHINE, BASE) || denied(HKEY_CURRENT_USER, BASE) || denied(HKEY_CURRENT_USER, &format!("{BASE}\\NonPackaged")) {
            return Some(BLOCKED.into());
        }
        None
    }
}

/// Is Windows keeping the microphone from desktop apps? (Before asking for it.)
pub fn mic_privacy_blocked() -> Option<String> {
    mic::privacy_blocked()
}

pub struct RecDone {
    pub w: u32,
    pub h: u32,
    pub secs: f64,
    pub frames: Vec<String>,
}

/// Frames a second in a recording: smooth enough to follow the pointer and a scroll.
pub const FPS: u32 = 30;
/// A recording keeps the screen's own size up to this wide (shrinking every frame costs
/// more than encoding it).
const REC_MAX_W: i32 = 2560;

/// Start recording the screen under the pointer into `out` (an .mp4). Every few seconds a
/// still is kept in `frames_dir` too: AI chats read pictures, not videos.
pub fn record_start(out: &Path, frames_dir: &Path, max_secs: u64, want_mic: bool, want_sys: bool, area: Option<(i32, i32, i32, i32)>) -> Result<Recording, String> {
    let a = match area {
        Some((x, y, w, h)) => Area { x, y, w: (w / 2 * 2).max(16), h: (h / 2 * 2).max(16) },
        None => screen_under_pointer().ok_or("No screen found under the pointer.")?,
    };
    let (tw, th) = fit(a, REC_MAX_W);
    // The microphone first: if Windows says no, the recording goes on without it, says why,
    // and the microphone can still come in part way (once it's allowed).
    let (m, mic_note, mic_blocked) = if want_mic {
        match mic::open(ARATE) {
            Ok(m) => (Some(m), None, false),
            Err(e) => {
                crate::log(&format!("recording: no microphone: {}", e.text));
                (None, Some(e.text), e.blocked)
            }
        }
    } else {
        (None, None, false)
    };
    // The computer's own sound, if it's wanted.
    let sys = if want_sys {
        match mic::open_system(ARATE) {
            Ok(x) => Some(x),
            Err(e) => {
                crate::log(&format!("recording: no computer sound: {}", e.text));
                None
            }
        }
    } else {
        None
    };
    let stop = Arc::new(AtomicBool::new(false));
    let mic_on = Arc::new(AtomicBool::new(m.is_some()));
    let sys_on = Arc::new(AtomicBool::new(sys.is_some()));
    let (sys_tx, sys_rx) = std::sync::mpsc::channel::<Option<mic::Mic>>();
    let sys_on2 = sys_on.clone();
    let level = Arc::new(AtomicU8::new(0));
    let audio = Arc::new(AtomicBool::new(true));
    let paused = Arc::new(AtomicBool::new(false));
    let paused2 = paused.clone();
    let (mic_tx, mic_rx) = std::sync::mpsc::channel::<Option<mic::Mic>>();
    let (out, frames_dir) = (out.to_path_buf(), frames_dir.to_path_buf());
    let (stop2, on2, level2, audio2) = (stop.clone(), mic_on.clone(), level.clone(), audio.clone());
    let (tx, rx) = std::sync::mpsc::channel::<Result<(), String>>();
    let job = std::thread::Builder::new()
        .name("catgpt-record".into())
        .spawn(move || {
            let sound = Sound { mic: m, rx: mic_rx, on: on2, level: level2, audio: audio2, paused: paused2, sys, sys_rx, sys_on: sys_on2 };
            record_loop(a, tw, th, &out, &frames_dir, &stop2, max_secs, tx, sound)
        })
        .map_err(|e| e.to_string())?;
    // Wait until the encoder is ready (or says why it isn't).
    match rx.recv_timeout(Duration::from_secs(6)) {
        Ok(Ok(())) => Ok(Recording { stop, job, mic_note, mic_blocked, mic_on, mic_tx, level, audio, paused, sys_on, sys_tx }),
        Ok(Err(e)) => Err(e),
        Err(_) => {
            stop.store(true, Ordering::SeqCst);
            Err("The video encoder didn't start.".into())
        }
    }
}

impl Recording {
    pub fn stop(self) -> Result<RecDone, String> {
        self.stop.store(true, Ordering::SeqCst);
        self.job.join().map_err(|_| "The recording stopped badly.".to_string())?
    }

    /// Pause (nothing more goes into the video) or carry on. The video has no gap: it picks
    /// up where it paused.
    pub fn set_paused(&self, on: bool) -> bool {
        self.paused.store(on, Ordering::SeqCst);
        true
    }

    /// The microphone is on in the recording right now.
    pub fn mic_on(&self) -> bool {
        self.mic_on.load(Ordering::SeqCst)
    }

    /// The microphone can be switched on and off part way (always on Windows, unless the
    /// sound encoder wasn't there).
    pub fn can_switch_mic(&self) -> bool {
        self.audio.load(Ordering::SeqCst)
    }

    /// How loud the microphone is right now, 0–100.
    pub fn level(&self) -> u8 {
        self.level.load(Ordering::Relaxed)
    }

    /// The computer's own sound is in the recording right now.
    pub fn system_on(&self) -> bool {
        self.sys_on.load(Ordering::SeqCst)
    }

    /// The computer's sound can be switched on and off part way (when the video has sound).
    pub fn can_switch_system(&self) -> bool {
        self.audio.load(Ordering::SeqCst)
    }

    /// Switch the computer's own sound on or off part way through.
    pub fn set_system(&self, on: bool) -> Result<(), MicError> {
        if on == self.system_on() {
            return Ok(());
        }
        if !self.audio.load(Ordering::SeqCst) {
            return Err(MicError { blocked: false, text: "This recording has no sound track (Windows' sound encoder didn't start).".into() });
        }
        if on {
            let x = mic::open_system(ARATE)?;
            self.sys_tx.send(Some(x)).map_err(|_| MicError { blocked: false, text: "The recording has finished.".into() })?;
        } else {
            let _ = self.sys_tx.send(None);
        }
        self.sys_on.store(on, Ordering::SeqCst);
        Ok(())
    }

    /// Switch the microphone on or off part way through (on: opens it, which can take a
    /// moment; off: lets go of it, so Windows' microphone light goes out).
    pub fn set_mic(&self, on: bool) -> Result<(), MicError> {
        if on == self.mic_on() {
            return Ok(());
        }
        if !self.audio.load(Ordering::SeqCst) {
            return Err(MicError { blocked: false, text: "This recording has no sound track (Windows' sound encoder didn't start).".into() });
        }
        if on {
            let m = mic::open(ARATE)?;
            self.mic_tx.send(Some(m)).map_err(|_| MicError { blocked: false, text: "The recording has finished.".into() })?;
            self.mic_on.store(true, Ordering::SeqCst);
        } else {
            let _ = self.mic_tx.send(None);
            self.mic_on.store(false, Ordering::SeqCst);
            self.level.store(0, Ordering::Relaxed);
        }
        Ok(())
    }
}

/// The recording's sound: the microphone (when it's on) and how to reach the controls.
struct Sound {
    mic: Option<mic::Mic>,
    rx: std::sync::mpsc::Receiver<Option<mic::Mic>>,
    on: Arc<AtomicBool>,
    level: Arc<AtomicU8>,
    audio: Arc<AtomicBool>,
    paused: Arc<AtomicBool>,
    /// The computer's own sound (when it's on), handed in or out like the microphone.
    sys: Option<mic::Mic>,
    sys_rx: std::sync::mpsc::Receiver<Option<mic::Mic>>,
    sys_on: Arc<AtomicBool>,
}

#[allow(clippy::too_many_arguments)]
fn record_loop(
    a: Area,
    tw: i32,
    th: i32,
    out: &Path,
    frames_dir: &Path,
    stop: &AtomicBool,
    max_secs: u64,
    ready: std::sync::mpsc::Sender<Result<(), String>>,
    mut sound: Sound,
) -> Result<RecDone, String> {
    use windows::core::HSTRING;
    use windows::Win32::Media::MediaFoundation::*;
    use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_MULTITHREADED};

    struct Mf;
    impl Drop for Mf {
        fn drop(&mut self) {
            unsafe {
                let _ = MFShutdown();
                CoUninitialize();
            }
        }
    }

    let fail = |e: String| {
        let _ = ready.send(Err(e.clone()));
        Err(e)
    };
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        if let Err(e) = MFStartup(MF_VERSION, MFSTARTUP_FULL) {
            CoUninitialize();
            return fail(format!("Media Foundation isn't available here ({e})."));
        }
        let _mf = Mf;
        let pack = |hi: u32, lo: u32| ((hi as u64) << 32) | lo as u64;
        // Enough for text to stay sharp while things move (a scroll, a window flying in).
        let bitrate = ((tw as f64 * th as f64 * FPS as f64 * 0.075) as u32).clamp(1_500_000, 9_000_000);
        let arate = ARATE;
        let with_audio = sound.audio.load(Ordering::SeqCst);
        let setup = |hw: bool| -> windows::core::Result<(IMFSinkWriter, u32, Option<u32>)> {
            // The graphics card's video encoder when there is one (the processor stays free).
            let writer = if hw {
                let mut attrs: Option<IMFAttributes> = None;
                MFCreateAttributes(&mut attrs, 2)?;
                let attrs = attrs.ok_or_else(windows::core::Error::empty)?;
                attrs.SetUINT32(&MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS, 1)?;
                MFCreateSinkWriterFromURL(&HSTRING::from(out.to_string_lossy().as_ref()), None, &attrs)?
            } else {
                MFCreateSinkWriterFromURL(&HSTRING::from(out.to_string_lossy().as_ref()), None, None)?
            };
            let ot = MFCreateMediaType()?;
            ot.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
            ot.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_H264)?;
            ot.SetUINT32(&MF_MT_AVG_BITRATE, bitrate)?;
            ot.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)?;
            ot.SetUINT64(&MF_MT_FRAME_SIZE, pack(tw as u32, th as u32))?;
            ot.SetUINT64(&MF_MT_FRAME_RATE, pack(FPS, 1))?;
            ot.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, pack(1, 1))?;
            let stream = writer.AddStream(&ot)?;
            let it = MFCreateMediaType()?;
            it.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
            it.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_RGB32)?;
            it.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)?;
            it.SetUINT64(&MF_MT_FRAME_SIZE, pack(tw as u32, th as u32))?;
            it.SetUINT64(&MF_MT_FRAME_RATE, pack(FPS, 1))?;
            it.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, pack(1, 1))?;
            // A positive stride: the rows come top first.
            it.SetUINT32(&MF_MT_DEFAULT_STRIDE, (tw * 4) as u32)?;
            writer.SetInputMediaType(stream, &it, None)?;
            // The sound track: mono AAC, from 16-bit sound. Always there (silent while the
            // microphone is off), so the microphone can come in part way.
            let mut astream = None;
            if with_audio {
                let ao = MFCreateMediaType()?;
                ao.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)?;
                ao.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_AAC)?;
                ao.SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, 16)?;
                ao.SetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND, arate)?;
                ao.SetUINT32(&MF_MT_AUDIO_NUM_CHANNELS, 1)?;
                ao.SetUINT32(&MF_MT_AUDIO_AVG_BYTES_PER_SECOND, 16_000)?;
                let a = writer.AddStream(&ao)?;
                let ai = MFCreateMediaType()?;
                ai.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio)?;
                ai.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_PCM)?;
                ai.SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, 16)?;
                ai.SetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND, arate)?;
                ai.SetUINT32(&MF_MT_AUDIO_NUM_CHANNELS, 1)?;
                ai.SetUINT32(&MF_MT_AUDIO_BLOCK_ALIGNMENT, 2)?;
                ai.SetUINT32(&MF_MT_AUDIO_AVG_BYTES_PER_SECOND, arate * 2)?;
                writer.SetInputMediaType(a, &ai, None)?;
                astream = Some(a);
            }
            writer.BeginWriting()?;
            Ok((writer, stream, astream))
        };
        let made = match setup(true) {
            Ok(x) => Ok(x),
            Err(e) => {
                crate::log(&format!("recording: the graphics card's encoder didn't take ({e}); the processor's instead"));
                let _ = std::fs::remove_file(out);
                setup(false)
            }
        };
        let (writer, stream, astream) = match made {
            Ok(x) => x,
            Err(e) if with_audio => {
                // The sound part didn't take: say so and record the picture alone.
                crate::log(&format!("recording: the sound encoder didn't start ({e}), recording without it"));
                sound.mic = None;
                sound.sys = None;
                sound.on.store(false, Ordering::SeqCst);
                sound.sys_on.store(false, Ordering::SeqCst);
                sound.audio.store(false, Ordering::SeqCst);
                return record_loop(a, tw, th, out, frames_dir, stop, max_secs, ready, sound);
            }
            Err(e) => return fail(format!("The video encoder didn't start ({e}).")),
        };
        let Some(mut g) = Grab::new(tw, th) else { return fail("Windows didn't give Cat Key the screen.".into()) };
        g.live = true;
        let _ = ready.send(Ok(()));

        let len = (tw * th * 4) as u32;
        let frame = Duration::from_nanos(1_000_000_000 / FPS as u64);
        let start = Instant::now();
        // Time spent paused: taken out of the video's clock, so it carries on without a gap.
        let gone = std::cell::Cell::new(Duration::ZERO);
        let clock = || start.elapsed().saturating_sub(gone.get());
        let mut n: u64 = 0;
        let mut frames: Vec<String> = Vec::new();
        let mut next_still = Duration::ZERO;
        let mut last_err = None;
        // Sound written so far (samples), and what's waiting to be written.
        let mut sound_at: u64 = 0;
        let mut pending: Vec<i16> = Vec::new();
        // What the microphone (or the computer) gave before the picture started isn't in it.
        if let Some(m) = &sound.mic {
            while m.rx.try_recv().is_ok() {}
        }
        if let Some(m) = &sound.sys {
            while m.rx.try_recv().is_ok() {}
        }
        // Each source's sound waiting to be mixed (they come in their own pieces and times).
        let mut q_mic: std::collections::VecDeque<i16> = std::collections::VecDeque::new();
        let mut q_sys: std::collections::VecDeque<i16> = std::collections::VecDeque::new();
        let write_sound = |samples: &[i16], at: u64| -> windows::core::Result<()> {
            let Some(a) = astream else { return Ok(()) };
            if samples.is_empty() {
                return Ok(());
            }
            let bytes = (samples.len() * 2) as u32;
            let buf = MFCreateMemoryBuffer(bytes)?;
            let mut p: *mut u8 = std::ptr::null_mut();
            buf.Lock(&mut p, None, None)?;
            std::ptr::copy_nonoverlapping(samples.as_ptr() as *const u8, p, bytes as usize);
            buf.Unlock()?;
            buf.SetCurrentLength(bytes)?;
            let s = MFCreateSample()?;
            s.AddBuffer(&buf)?;
            s.SetSampleTime((at as i64) * 10_000_000 / arate as i64)?;
            s.SetSampleDuration((samples.len() as i64) * 10_000_000 / arate as i64)?;
            writer.WriteSample(a, &s)
        };
        // Each frame carries the time it was taken: a slow one makes the next wait less (and a
        // missed one is skipped), and the video never plays faster than it happened.
        let mut slot: u64 = 0;
        let mut last_t: i64 = -1;
        while !stop.load(Ordering::SeqCst) && clock() < Duration::from_secs(max_secs) {
            if sound.paused.load(Ordering::SeqCst) {
                let t0 = Instant::now();
                while sound.paused.load(Ordering::SeqCst) && !stop.load(Ordering::SeqCst) {
                    std::thread::sleep(Duration::from_millis(40));
                    // What the microphone (or the computer) gives meanwhile isn't kept.
                    if let Some(m) = &sound.mic {
                        while m.rx.try_recv().is_ok() {}
                    }
                    if let Some(m) = &sound.sys {
                        while m.rx.try_recv().is_ok() {}
                    }
                    q_mic.clear();
                    q_sys.clear();
                }
                gone.set(gone.get() + t0.elapsed());
                sound.level.store(0, Ordering::Relaxed);
                slot = (clock().as_nanos() / frame.as_nanos()) as u64;
                continue;
            }
            let due = frame * slot as u32;
            let now = clock();
            if now < due {
                std::thread::sleep(due - now);
            }
            slot = (clock().as_nanos() / frame.as_nanos()) as u64 + 1;
            let t = (clock().as_nanos() / 100) as i64;
            if !g.take(a) {
                continue;
            }
            let t = t.max(last_t + 1);
            last_t = t;
            let write = || -> windows::core::Result<()> {
                let buf = MFCreateMemoryBuffer(len)?;
                let mut p: *mut u8 = std::ptr::null_mut();
                buf.Lock(&mut p, None, None)?;
                std::ptr::copy_nonoverlapping(g.pixels().as_ptr(), p, len as usize);
                buf.Unlock()?;
                buf.SetCurrentLength(len)?;
                let s = MFCreateSample()?;
                s.AddBuffer(&buf)?;
                s.SetSampleTime(t)?;
                s.SetSampleDuration(10_000_000 / FPS as i64)?;
                writer.WriteSample(stream, &s)
            };
            if let Err(e) = write() {
                last_err = Some(e.to_string());
                break;
            }
            // The microphone, or the computer's sound, coming in or going out (the controls).
            while let Ok(m) = sound.rx.try_recv() {
                if let Some(m) = &m {
                    while m.rx.try_recv().is_ok() {} // only from now on
                }
                sound.mic = m;
                q_mic.clear();
                sound.level.store(0, Ordering::Relaxed);
            }
            while let Ok(m) = sound.sys_rx.try_recv() {
                if let Some(m) = &m {
                    while m.rx.try_recv().is_ok() {}
                }
                sound.sys = m;
                q_sys.clear();
            }
            // The sound since the last frame: the microphone and the computer's sound added
            // together, sample by sample, a quarter of a second behind the picture (so both
            // have arrived); silence where neither has anything, so it keeps time.
            if astream.is_some() {
                let lag = arate as u64 / 4;
                let due = ((clock().as_secs_f64() * arate as f64) as u64).saturating_sub(lag);
                let mut peak = 0i32;
                if let Some(m) = &sound.mic {
                    while let Ok(v) = m.rx.try_recv() {
                        peak = v.iter().fold(peak, |p, s| p.max((*s as i32).abs()));
                        q_mic.extend(v);
                    }
                }
                sound.level.store(if sound.mic.is_some() { ((peak as f32 / 32767.0).sqrt() * 100.0).round().clamp(0.0, 100.0) as u8 } else { 0 }, Ordering::Relaxed);
                if let Some(m) = &sound.sys {
                    while let Ok(v) = m.rx.try_recv() {
                        q_sys.extend(v);
                    }
                }
                // A source that runs ahead (a device's clock is never exactly the video's)
                // drops its oldest bit, so it never drifts out of step.
                for q in [&mut q_mic, &mut q_sys] {
                    let most = arate as usize / 2;
                    if q.len() > most {
                        let extra = q.len() - most / 2;
                        q.drain(..extra);
                    }
                }
                let have = sound_at + pending.len() as u64;
                if have < due {
                    for _ in 0..(due - have) {
                        let v = q_mic.pop_front().unwrap_or(0) as i32 + q_sys.pop_front().unwrap_or(0) as i32;
                        pending.push(v.clamp(-32768, 32767) as i16);
                    }
                }
                if pending.len() >= 2048 {
                    if let Err(e) = write_sound(&pending, sound_at) {
                        crate::log(&format!("recording: sound: {e}"));
                    }
                    sound_at += pending.len() as u64;
                    pending.clear();
                }
            }
            // A still for the AI every 3 seconds (the first one at once).
            if clock() >= next_still && frames.len() < 40 {
                let p = frames_dir.join(format!("frame{:02}.jpg", frames.len() + 1));
                if save_jpeg(&p, g.pixels(), tw, th, 78).is_ok() {
                    frames.push(p.to_string_lossy().to_string());
                }
                next_still += Duration::from_secs(3);
            }
            n += 1;
        }
        let secs = clock().as_secs_f64();
        if astream.is_some() {
            // What's left of both, mixed, up to the end of the picture.
            if let Some(m) = sound.mic.take() {
                while let Ok(v) = m.rx.try_recv() {
                    q_mic.extend(v);
                }
            }
            if let Some(m) = sound.sys.take() {
                while let Ok(v) = m.rx.try_recv() {
                    q_sys.extend(v);
                }
            }
            let end = (secs * arate as f64) as u64;
            let have = sound_at + pending.len() as u64;
            for _ in have..end {
                let v = q_mic.pop_front().unwrap_or(0) as i32 + q_sys.pop_front().unwrap_or(0) as i32;
                pending.push(v.clamp(-32768, 32767) as i16);
            }
            // The sound track is never empty (an empty one can stop the file being finished).
            if sound_at == 0 && pending.is_empty() {
                pending.resize((secs * arate as f64) as usize + 1, 0);
            }
            if let Err(e) = write_sound(&pending, sound_at) {
                crate::log(&format!("recording: sound: {e}"));
            }
        }
        sound.on.store(false, Ordering::SeqCst);
        sound.sys_on.store(false, Ordering::SeqCst);
        sound.level.store(0, Ordering::Relaxed);
        writer.Finalize().map_err(|e| format!("The video couldn't be finished ({e})."))?;
        if let Some(e) = last_err {
            if n < 2 {
                return Err(format!("The recording stopped: {e}"));
            }
        }
        Ok(RecDone { w: tw as u32, h: th as u32, secs, frames })
    }
}

// ------------------------------------------------------------------ the AI apps

/// The exe of the window in front, lower case ("claude.exe").
pub fn front_exe() -> String {
    unsafe {
        let fg: HWND = GetForegroundWindow();
        if fg.is_null() {
            return String::new();
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(fg, &mut pid);
        crate::win::process_path(pid).map(|p| crate::win::file_name_lower(&p)).unwrap_or_default()
    }
}

/// The title of the window in front ("Gemini - Google Chrome").
pub fn front_title() -> String {
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetWindowTextLengthW, GetWindowTextW};
    unsafe {
        let fg: HWND = GetForegroundWindow();
        if fg.is_null() {
            return String::new();
        }
        let len = GetWindowTextLengthW(fg);
        if len <= 0 {
            return String::new();
        }
        let mut buf = vec![0u16; len as usize + 1];
        let n = GetWindowTextW(fg, buf.as_mut_ptr(), buf.len() as i32);
        String::from_utf16_lossy(&buf[..n.max(0) as usize])
    }
}

/// Bring a running app's window to the front (by words in its exe name). False if none is open.
pub fn activate(words: &[&str]) -> bool {
    let items = crate::win::switch_windows();
    let hit = items.iter().find(|i| {
        let e = i.exe.to_lowercase();
        words.iter().any(|w| e.contains(w))
    });
    match hit {
        Some(i) => crate::win::switch_to(&i.id, false),
        None => false,
    }
}

fn key(vk: u16, up: bool) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT { wVk: vk, wScan: 0, dwFlags: if up { KEYEVENTF_KEYUP } else { 0 }, time: 0, dwExtraInfo: crate::hook::MARK },
        },
    }
}

/// Press a shortcut in whatever is in front: modifiers ("ctrl", "alt", "shift") and a key
/// ("v", "n", "enter", "1"…"9").
pub fn press(mods: &[&str], k: &str) {
    let vk_of = |m: &str| match m {
        "ctrl" => 0x11u16,
        "alt" => 0x12,
        "shift" => 0x10,
        _ => 0,
    };
    let main: u16 = match k {
        "enter" => 0x0D,
        "tab" => 0x09,
        k if k.len() == 1 => k.to_ascii_uppercase().as_bytes()[0] as u16,
        _ => return,
    };
    let mut seq: Vec<INPUT> = Vec::new();
    for m in mods {
        let v = vk_of(m);
        if v != 0 {
            seq.push(key(v, false));
        }
    }
    seq.push(key(main, false));
    seq.push(key(main, true));
    for m in mods.iter().rev() {
        let v = vk_of(m);
        if v != 0 {
            seq.push(key(v, true));
        }
    }
    unsafe {
        SendInput(seq.len() as u32, seq.as_ptr(), size_of::<INPUT>() as i32);
    }
}

/// The paste shortcut on this computer.
pub fn paste() {
    press(&["ctrl"], "v");
}


/// The window in front now, as the app switcher names it (its handle), to go back to later.
pub fn front_id() -> Option<String> {
    unsafe {
        let fg = GetForegroundWindow();
        if fg.is_null() {
            return None;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(fg, &mut pid);
        (pid != std::process::id()).then(|| (fg as usize).to_string())
    }
}

// ------------------------------------------------------------------ Claude's recent chats

/// The chats in the Claude app's sidebar, most recent first: (title, chat id). Read through UI
/// Automation, the way screen readers read them.
pub fn claude_recent() -> Vec<(String, String)> {
    use windows::core::{Interface, BSTR};
    use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED};
    use windows::Win32::System::Variant::VARIANT;
    use windows::Win32::UI::Accessibility::*;
    let Some(win) = crate::win::switch_windows().into_iter().find(|i| i.exe.to_lowercase().contains("claude")) else { return Vec::new() };
    let Ok(h) = win.id.parse::<usize>() else { return Vec::new() };
    let mut out: Vec<(String, String)> = Vec::new();
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let mut run = || -> windows::core::Result<()> {
            let auto: IUIAutomation = CoCreateInstance(&CUIAutomation8, None, CLSCTX_INPROC_SERVER)
                .or_else(|_| CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER))?;
            if let Ok(a2) = auto.cast::<IUIAutomation2>() {
                let _ = a2.SetConnectionTimeout(2000);
                let _ = a2.SetTransactionTimeout(3000);
            }
            let root = auto.ElementFromHandle(windows::Win32::Foundation::HWND(h as *mut core::ffi::c_void))?;
            let cond = auto.CreatePropertyCondition(UIA_ControlTypePropertyId, &VARIANT::from(UIA_HyperlinkControlTypeId.0))?;
            let all = root.FindAll(TreeScope_Descendants, &cond)?;
            for i in 0..all.Length()?.min(400) {
                let Ok(el) = all.GetElement(i) else { continue };
                let url = el.GetCurrentPropertyValue(UIA_ValueValuePropertyId).ok().and_then(|v| BSTR::try_from(&v).ok()).map(|b| b.to_string()).unwrap_or_default();
                let Some(rest) = url.split("/chat/").nth(1) else { continue };
                let id: String = rest.chars().take_while(|c| c.is_ascii_hexdigit() || *c == '-').collect();
                if id.len() < 32 || out.iter().any(|(_, x)| *x == id) {
                    continue;
                }
                let name = el.CurrentName().map(|b| b.to_string()).unwrap_or_default();
                out.push((if name.trim().is_empty() { "A chat".into() } else { name.chars().take(80).collect() }, id));
                if out.len() >= 15 {
                    break;
                }
            }
            Ok(())
        };
        if let Err(e) = run() {
            crate::log(&format!("catgpt: Claude's chats couldn't be read ({e})"));
        }
    }
    out
}

/// A picture of part of the screen (x, y, w, h in physical pixels), no wider than `max_w`,
/// as JPEG bytes: (bytes, width, height). Drift flies it in and out of a bubble.
pub fn grab_jpeg(area: (i32, i32, i32, i32), max_w: i32, quality: u8) -> Option<(Vec<u8>, i32, i32)> {
    let a = Area { x: area.0, y: area.1, w: area.2.max(2), h: area.3.max(2) };
    let (tw, th) = fit(a, max_w);
    unsafe {
        let g = Grab::new(tw, th)?;
        if !g.take(a) {
            return None;
        }
        let mut out = Vec::new();
        let enc = jpeg_encoder::Encoder::new(&mut out, quality);
        enc.encode(g.pixels(), tw as u16, th as u16, jpeg_encoder::ColorType::Bgra).ok()?;
        Some((out, tw, th))
    }
}
