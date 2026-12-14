//! OCR: drag around some text on the screen and Cat Key copies the words in it. The reading
//! is done on this computer, by the system's own text recognition: Windows' OCR engine (the
//! languages you have in Windows), or macOS's Vision. Nothing is sent anywhere.

/// The text in a rectangle of the screen (physical pixels on the whole desktop).
#[cfg(windows)]
pub fn read_area(px: i32, py: i32, pw: i32, ph: i32) -> Result<String, String> {
    let shot = crate::glass::screen_bgra(px, py, pw, ph).ok_or("Couldn't read that part of the screen.")?;
    // Windows' reader on a thread of its own (it wants a plain background thread, which the
    // one a button press arrives on isn't always).
    let h = std::thread::Builder::new().name("catkey-ocr".into()).spawn(move || read_pixels(shot, pw as usize, ph as usize)).map_err(|e| e.to_string())?;
    let r = h.join().unwrap_or_else(|_| Err("Windows' text reader stopped.".into()));
    match &r {
        Ok(t) => crate::log(&format!("ocr: read {pw}x{ph} at {px},{py}: {} characters", t.chars().count())),
        Err(e) => crate::log(&format!("ocr: {pw}x{ph} at {px},{py} failed: {e}")),
    }
    r
}

#[cfg(windows)]
fn read_pixels(shot: Vec<u8>, w: usize, h: usize) -> Result<String, String> {
    use windows::Media::Ocr::OcrEngine;
    let engine = engine()?;
    let max = OcrEngine::MaxImageDimension().unwrap_or(10000) as usize;
    // Three tries, the plain picture first: bigger with room round it (letters at the very
    // edge, or small ones, are missed), then in grey with the contrast pulled out, then that
    // turned light-on-dark to dark-on-light (big pale letters over a picture).
    let scale = if h < 80 { 3 } else if h < 400 && w < 1600 { 2 } else { 1 };
    let mut last_err = None;
    for attempt in 0..3 {
        let (img, iw, ih) = prepare(&shot, w, h, scale, attempt);
        if iw > max || ih > max {
            return Err("That area is too big to read in one go: drag around less.".into());
        }
        match recognise(&engine, &img, iw as i32, ih as i32) {
            Ok(t) if !t.trim().is_empty() => return Ok(t),
            Ok(_) => {}
            Err(e) => last_err = Some(format!("Windows couldn't read the text: {}", e.message())),
        }
    }
    match last_err {
        Some(e) => Err(e),
        None => Ok(String::new()),
    }
}

/// Windows' reader: in your Windows languages, or failing that any language it has.
#[cfg(windows)]
fn engine() -> Result<windows::Media::Ocr::OcrEngine, String> {
    use windows::Media::Ocr::OcrEngine;
    if let Ok(e) = OcrEngine::TryCreateFromUserProfileLanguages() {
        return Ok(e);
    }
    if let Ok(langs) = OcrEngine::AvailableRecognizerLanguages() {
        for l in langs {
            if let Ok(e) = OcrEngine::TryCreateFromLanguage(&l) {
                crate::log(&format!("ocr: reading as {}", l.LanguageTag().map(|t| t.to_string()).unwrap_or_default()));
                return Ok(e);
            }
        }
    }
    Err("Windows has no text reading for your language yet. In Windows Settings › Time & language › Language & region, open your language's options and add “Optical character recognition”.".into())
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

/// The picture made ready: `scale` times the size, a margin of its own edge colour round it;
/// attempt 1 in grey with the contrast stretched, attempt 2 that turned inside out.
#[cfg(windows)]
fn prepare(src: &[u8], w: usize, h: usize, scale: usize, attempt: u8) -> (Vec<u8>, usize, usize) {
    const PAD: usize = 24;
    let (ow, oh) = (w * scale + 2 * PAD, h * scale + 2 * PAD);
    let (mut lo, mut hi) = (255u32, 0u32);
    let grey = |p: &[u8]| (p[0] as u32 * 11 + p[1] as u32 * 59 + p[2] as u32 * 30) / 100;
    if attempt > 0 {
        for p in src.chunks_exact(4) {
            let g = grey(p);
            lo = lo.min(g);
            hi = hi.max(g);
        }
    }
    let span = (hi.saturating_sub(lo)).max(1);
    let tone = |p: &[u8]| -> [u8; 4] {
        if attempt == 0 {
            return [p[0], p[1], p[2], 255];
        }
        let mut g = ((grey(p).saturating_sub(lo)) * 255 / span).min(255) as u8;
        if attempt == 2 {
            g = 255 - g;
        }
        [g, g, g, 255]
    };
    let edge = tone(&src[0..4]);
    let mut out = Vec::with_capacity(ow * oh * 4);
    for _ in 0..ow * oh {
        out.extend_from_slice(&edge);
    }
    for y in 0..h {
        for x in 0..w {
            let t = tone(&src[(y * w + x) * 4..(y * w + x) * 4 + 4]);
            for dy in 0..scale {
                let row = (PAD + y * scale + dy) * ow;
                for dx in 0..scale {
                    let i = (row + PAD + x * scale + dx) * 4;
                    out[i..i + 4].copy_from_slice(&t);
                }
            }
        }
    }
    (out, ow, oh)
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

/// Put the words on the clipboard. True when it worked.
pub fn copy(text: &str) -> bool {
    // (On a Mac, macos.rs is the `win` module: the same name on both.)
    crate::win::clipboard_write_text(text)
}
