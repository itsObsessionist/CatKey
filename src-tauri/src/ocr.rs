//! OCR: drag around some text on the screen and Cat Key copies the words in it. The reading
//! is done on this computer, by the system's own text recognition: Windows' OCR engine (the
//! languages you have in Windows), or macOS's Vision. Nothing is sent anywhere.

/// The text in a rectangle of the screen (physical pixels on the whole desktop).
#[cfg(windows)]
pub fn read_area(px: i32, py: i32, pw: i32, ph: i32) -> Result<String, String> {
    use windows::Graphics::Imaging::{BitmapAlphaMode, BitmapPixelFormat, SoftwareBitmap};
    use windows::Media::Ocr::OcrEngine;
    use windows::Storage::Streams::DataWriter;
    let (mut w, mut h) = (pw, ph);
    let mut px_bytes = crate::glass::screen_bgra(px, py, pw, ph).ok_or("Couldn't read that part of the screen.")?;
    // Small text reads better twice the size.
    if h < 220 && w < 2400 {
        px_bytes = double(&px_bytes, w as usize, h as usize);
        w *= 2;
        h *= 2;
    }
    let max = OcrEngine::MaxImageDimension().unwrap_or(10000) as i32;
    if w > max || h > max {
        return Err("That area is too big to read in one go: drag around less.".into());
    }
    for p in px_bytes.chunks_exact_mut(4) {
        p[3] = 255;
    }
    let run = || -> windows::core::Result<String> {
        let writer = DataWriter::new()?;
        writer.WriteBytes(&px_bytes)?;
        let buf = writer.DetachBuffer()?;
        let bmp = SoftwareBitmap::CreateCopyWithAlphaFromBuffer(&buf, BitmapPixelFormat::Bgra8, w, h, BitmapAlphaMode::Premultiplied)?;
        let engine = OcrEngine::TryCreateFromUserProfileLanguages()?;
        let res = engine.RecognizeAsync(&bmp)?.join()?;
        let mut out = Vec::new();
        for line in res.Lines()? {
            out.push(line.Text()?.to_string());
        }
        Ok(out.join("\n"))
    };
    run().map_err(|e| format!("Windows couldn't read the text: {}", e.message()))
}

/// Each pixel made into four (bigger letters for the reader).
#[cfg(windows)]
fn double(src: &[u8], w: usize, h: usize) -> Vec<u8> {
    let mut out = vec![0u8; w * h * 16];
    let row = w * 8;
    for y in 0..h {
        for x in 0..w {
            let p = &src[(y * w + x) * 4..(y * w + x) * 4 + 4];
            for (dy, dx) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
                let i = (y * 2 + dy) * row + (x * 2 + dx) * 4;
                out[i..i + 4].copy_from_slice(p);
            }
        }
    }
    out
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
  const handler = $.VNImageRequestHandler.alloc.initWithURLOptions(url, $({}));
  const ok = handler.performRequestsError($([req]), null);
  if (!ok) return '';
  const res = req.results;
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
    #[cfg(windows)]
    {
        crate::win::clipboard_write_text(text)
    }
    #[cfg(target_os = "macos")]
    {
        crate::macos::clipboard_write_text(text)
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = text;
        false
    }
}
