//! OCR: drag around some text on the screen and Cat Key copies the words in it. The reading
//! is done on this computer, by the system's own text recognition: Windows' OCR engine (the
//! languages you have in Windows), or macOS's Vision. Nothing is sent anywhere.

/// The text in a rectangle of the screen (physical pixels on the whole desktop).
///
/// 2.25.13: the picture is enlarged only as much as Windows' reader takes, and made smaller when the
/// area is bigger than that (up to 2.25.12 a wide line of text was refused with "drag around less");
/// the screen is read once the picker's dimming is really gone, windows drawn in layers included; and
/// when the reader of your Windows language finds nothing, the other languages Windows reads try.
#[cfg(windows)]
pub fn read_area(px: i32, py: i32, pw: i32, ph: i32) -> Result<String, String> {
    // The picker's dimming off the screen first: two frames of the desktop drawn without it.
    unsafe {
        windows_sys::Win32::Graphics::Dwm::DwmFlush();
        windows_sys::Win32::Graphics::Dwm::DwmFlush();
    }
    let shot = crate::glass::screen_bgra(px, py, pw, ph).ok_or("Couldn't read that part of the screen.")?;
    // Windows' reader on a thread of its own (it wants a plain background thread, which the
    // one a button press arrives on isn't always).
    let h = std::thread::Builder::new().name("catkey-ocr".into()).spawn(move || read_pixels(shot, pw as usize, ph as usize)).map_err(|e| e.to_string())?;
    let r = h.join().unwrap_or_else(|_| Err("Windows' text reader stopped.".into()));
    match &r {
        Ok((t, how)) => crate::log(&format!("ocr: read {pw}x{ph} at {px},{py}: {} characters ({how})", t.chars().count())),
        Err(e) => crate::log(&format!("ocr: {pw}x{ph} at {px},{py} failed: {e}")),
    }
    r.map(|(t, _)| t)
}

/// The words and how they were read ("en-US, twice the size").
#[cfg(windows)]
fn read_pixels(shot: Vec<u8>, w: usize, h: usize) -> Result<(String, String), String> {
    use catkey_core::ocrprep::{prepare, scale_for};
    use windows::Media::Ocr::OcrEngine;
    let engines = engines()?;
    let max = OcrEngine::MaxImageDimension().unwrap_or(2600).clamp(200, 10_000) as usize;
    let scale = scale_for(w, h, max);
    let size = if scale >= 3.0 { "three times the size".to_string() } else if scale >= 2.0 { "twice the size".to_string() } else if scale >= 1.0 { "as it is".to_string() } else { format!("{:.0}% of the size", scale * 100.0) };
    let mut last_err = None;
    // The plain picture first; then in grey with the contrast pulled out; then that turned light-on-
    // dark to dark-on-light (big pale letters over a picture). The other languages, only if the
    // reader of yours found nothing at all.
    for (n, (tag, engine)) in engines.iter().enumerate() {
        for attempt in 0..if n == 0 { 3 } else { 2 } {
            let (img, iw, ih) = prepare(&shot, w, h, scale, attempt);
            match recognise(engine, &img, iw as i32, ih as i32) {
                Ok(t) if !t.trim().is_empty() => return Ok((t, format!("{tag}, {size}, try {}", attempt + 1))),
                Ok(_) => {}
                Err(e) => last_err = Some(format!("Windows couldn't read the text: {}", e.message())),
            }
        }
    }
    match last_err {
        Some(e) => Err(e),
        None => Ok((String::new(), size)),
    }
}

/// Windows' readers: the one for your Windows languages first, then up to three more of the
/// languages it can read.
#[cfg(windows)]
fn engines() -> Result<Vec<(String, windows::Media::Ocr::OcrEngine)>, String> {
    use windows::Media::Ocr::OcrEngine;
    let tag_of = |e: &OcrEngine| e.RecognizerLanguage().and_then(|l| l.LanguageTag()).map(|t| t.to_string()).unwrap_or_default();
    let mut out: Vec<(String, OcrEngine)> = Vec::new();
    if let Ok(e) = OcrEngine::TryCreateFromUserProfileLanguages() {
        out.push((tag_of(&e), e));
    }
    if let Ok(langs) = OcrEngine::AvailableRecognizerLanguages() {
        for l in langs {
            if out.len() >= 4 {
                break;
            }
            let tag = l.LanguageTag().map(|t| t.to_string()).unwrap_or_default();
            if out.iter().any(|(t, _)| t.eq_ignore_ascii_case(&tag)) {
                continue;
            }
            if let Ok(e) = OcrEngine::TryCreateFromLanguage(&l) {
                out.push((tag, e));
            }
        }
    }
    if out.is_empty() {
        return Err("Windows has no text reading for your language yet. In Windows Settings › Time & language › Language & region, open your language's options and add “Optical character recognition”.".into());
    }
    Ok(out)
}

#[cfg(windows)]
fn recognise(engine: &windows::Media::Ocr::OcrEngine, bgra: &[u8], w: i32, h: i32) -> windows::core::Result<String> {
    use windows::Graphics::Imaging::{BitmapAlphaMode, BitmapPixelFormat, SoftwareBitmap};
    use windows::Storage::Streams::DataWriter;
    let writer = DataWriter::new()?;
    writer.WriteBytes(bgra)?;
    let buf = writer.DetachBuffer()?;
    let bmp = SoftwareBitmap::CreateCopyWithAlphaFromBuffer(&buf, BitmapPixelFormat::Bgra8, w, h, BitmapAlphaMode::Ignore)?;
    let res = engine.RecognizeAsync(&bmp)?.join()?;
    let mut out = Vec::new();
    for line in res.Lines()? {
        out.push(line.Text()?.to_string());
    }
    Ok(out.join("\n"))
}

/// The text in a picture (macOS's Vision, through the system's own script runner).
#[cfg(target_os = "macos")]
pub fn read_picture(path: &std::path::Path) -> Result<String, String> {
    const JS: &str = r#"
ObjC.import('Vision');
ObjC.import('Foundation');
function run(argv) {
  const url = $.NSURL.fileURLWithPath(argv[0]);
  const req = $.VNRecognizeTextRequest.alloc.init;
  req.recognitionLevel = 0;
  req.usesLanguageCorrection = true;
  // macOS 13 and later: read whatever language it is.
  try { req.automaticallyDetectsLanguage = true; } catch (e) {}
  const handler = $.VNImageRequestHandler.alloc.initWithURLOptions(url, $.NSDictionary.dictionary);
  const err = $();
  const ok = handler.performRequestsError($.NSArray.arrayWithObject(req), err);
  if (!ok) { let why = 'no answer'; try { why = ObjC.unwrap(err.localizedDescription) || why; } catch (e) {} throw new Error('Vision: ' + why); }
  const res = req.results;
  if (!res || res.isNil()) return '';
  const out = [];
  for (let i = 0; i < res.count; i++) {
    const c = res.objectAtIndex(i).topCandidates(1);
    if (c.count > 0) out.push(ObjC.unwrap(c.objectAtIndex(0).string));
  }
  return out.join('\n');
}
"#;
    let o = std::process::Command::new("/usr/bin/osascript")
        .args(["-l", "JavaScript", "-e", JS, &path.to_string_lossy()])
        .output()
        .map_err(|e| format!("osascript: {e}"))?;
    if !o.status.success() {
        return Err(format!("macOS couldn't read the text: {}", String::from_utf8_lossy(&o.stderr).trim()));
    }
    Ok(String::from_utf8_lossy(&o.stdout).trim_end_matches('\n').to_string())
}

/// Put the words on the clipboard. True when it worked. Another app can hold the clipboard for a
/// moment (a clipboard manager reading what changed): it's tried again for up to a second.
pub fn copy(text: &str) -> bool {
    // (On a Mac, macos.rs is the `win` module: the same name on both.)
    for wait in [0u64, 150, 300, 550] {
        std::thread::sleep(std::time::Duration::from_millis(wait));
        if crate::win::clipboard_write_text(text) {
            return true;
        }
    }
    false
}
