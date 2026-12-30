//! The picture of an area of the screen, made ready for the system's text reader (Windows' OCR).
//!
//! The reader misses small letters and letters at the very edge, so the picture is enlarged with
//! room round it; it also has a largest size it takes (Windows says 2600 pixels a side). Up to 2.25.12
//! the picture was always enlarged two or three times, and an area bigger than the reader takes after
//! that was refused ("drag around less"): a single line of text 900 pixels wide was three times that,
//! too wide, and a drag across a 2560-pixel screen was too wide even as it was. Now the enlargement is
//! the most that fits, and an area too big for the reader is made smaller to fit.

/// Room round the picture, in its own edge colour.
pub const PAD: usize = 24;

/// How much bigger (or, above 1, smaller) the picture of a `w`×`h` area is made for a reader that
/// takes `max` pixels a side: three times for a line of text, twice for a few lines, as it is for
/// more, and never more than fits.
pub fn scale_for(w: usize, h: usize, max: usize) -> f64 {
    let (w, h) = (w.max(1), h.max(1));
    let wanted: f64 = if h < 80 { 3.0 } else if h < 400 { 2.0 } else { 1.0 };
    let room = max.saturating_sub(2 * PAD).max(16) as f64;
    let fits = (room / w as f64).min(room / h as f64);
    if fits >= 1.0 {
        // Whole steps keep the letters' strokes even.
        wanted.min(fits.floor())
    } else {
        fits
    }
}

/// The picture made ready, `scale` times the size (a whole number to enlarge, any number below 1 to
/// make smaller), with PAD of its own edge colour round it. Attempt 0 is the picture as it is;
/// attempt 1 in grey with the contrast stretched; attempt 2 that turned inside out (pale letters
/// over a picture). Returns the BGRA pixels, the width and the height.
pub fn prepare(src: &[u8], w: usize, h: usize, scale: f64, attempt: u8) -> (Vec<u8>, usize, usize) {
    let (tw, th) = if scale >= 1.0 {
        let s = scale.floor() as usize;
        (w * s, h * s)
    } else {
        (((w as f64 * scale).floor() as usize).max(1), ((h as f64 * scale).floor() as usize).max(1))
    };
    let (ow, oh) = (tw + 2 * PAD, th + 2 * PAD);
    let grey = |p: &[u8]| (p[0] as u32 * 11 + p[1] as u32 * 59 + p[2] as u32 * 30) / 100;
    let (mut lo, mut hi) = (255u32, 0u32);
    if attempt > 0 {
        for p in src.chunks_exact(4) {
            let g = grey(p);
            lo = lo.min(g);
            hi = hi.max(g);
        }
    }
    let span = hi.saturating_sub(lo).max(1);
    let tone = |p: [u32; 3]| -> [u8; 4] {
        if attempt == 0 {
            return [p[0] as u8, p[1] as u8, p[2] as u8, 255];
        }
        let g = (p[0] * 11 + p[1] * 59 + p[2] * 30) / 100;
        let mut g = ((g.saturating_sub(lo)) * 255 / span).min(255) as u8;
        if attempt == 2 {
            g = 255 - g;
        }
        [g, g, g, 255]
    };
    let at = |x: usize, y: usize| -> [u32; 3] {
        let i = (y * w + x) * 4;
        [src[i] as u32, src[i + 1] as u32, src[i + 2] as u32]
    };
    let edge = tone(at(0, 0));
    let mut out = Vec::with_capacity(ow * oh * 4);
    for _ in 0..ow * oh {
        out.extend_from_slice(&edge);
    }
    for ty in 0..th {
        for tx in 0..tw {
            let px = if scale >= 1.0 {
                let s = scale.floor() as usize;
                at(tx / s, ty / s)
            } else {
                // The average of the pixels this one stands for.
                let (x0, x1) = (tx * w / tw, ((tx + 1) * w / tw).max(tx * w / tw + 1).min(w));
                let (y0, y1) = (ty * h / th, ((ty + 1) * h / th).max(ty * h / th + 1).min(h));
                let mut sum = [0u32; 3];
                for y in y0..y1 {
                    for x in x0..x1 {
                        let p = at(x, y);
                        sum[0] += p[0];
                        sum[1] += p[1];
                        sum[2] += p[2];
                    }
                }
                let n = ((x1 - x0) * (y1 - y0)).max(1) as u32;
                [sum[0] / n, sum[1] / n, sum[2] / n]
            };
            let i = ((PAD + ty) * ow + PAD + tx) * 4;
            out[i..i + 4].copy_from_slice(&tone(px));
        }
    }
    (out, ow, oh)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wide_line_is_enlarged_as_much_as_fits() {
        // One line of text across 900 pixels: up to 2.25.12 three times that, and refused.
        let s = scale_for(900, 30, 2600);
        assert_eq!(s, 2.0);
        assert!(900.0 * s + 2.0 * PAD as f64 <= 2600.0);
        assert_eq!(scale_for(309, 35, 2600), 3.0);
        assert_eq!(scale_for(1300, 300, 2600), 1.0);
        assert_eq!(scale_for(800, 600, 2600), 1.0);
    }

    #[test]
    fn an_area_too_big_for_the_reader_is_made_smaller() {
        for (w, h) in [(2560, 1440), (2560, 40), (3840, 2160), (1, 9000)] {
            let s = scale_for(w, h, 2600);
            let (_, ow, oh) = prepare(&vec![200u8; w * h * 4], w, h, s, 0);
            assert!(ow <= 2600 && oh <= 2600, "{w}x{h} came out {ow}x{oh}");
            assert!(ow > 2 * PAD && oh > 2 * PAD);
        }
    }

    #[test]
    fn the_picture_keeps_what_it_shows() {
        // A white picture with one black pixel in the middle, two times bigger.
        let (w, h) = (5, 3);
        let mut src = vec![255u8; w * h * 4];
        let mid = (w + 2) * 4;
        src[mid..mid + 3].copy_from_slice(&[0, 0, 0]);
        let (out, ow, oh) = prepare(&src, w, h, 2.0, 0);
        assert_eq!((ow, oh), (w * 2 + 2 * PAD, h * 2 + 2 * PAD));
        let px = |x: usize, y: usize| out[((PAD + y) * ow + PAD + x) * 4];
        assert_eq!(px(4, 2), 0);
        assert_eq!(px(5, 3), 0);
        assert_eq!(px(0, 0), 255);
        // Turned inside out for the third try.
        let (out, ow, _) = prepare(&src, w, h, 2.0, 2);
        assert_eq!(out[((PAD + 2) * ow + PAD + 4) * 4], 255);
        // Made smaller, the black pixel greys the pixel it falls in.
        let (out, ow, _) = prepare(&src, w, h, 0.5, 0);
        assert!(out[(PAD * ow + PAD + 1) * 4] < 255);
    }
}
