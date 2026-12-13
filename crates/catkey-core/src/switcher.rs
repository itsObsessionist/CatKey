//! The app switcher's geometry: when the pointer is resting in the hot spot, where the
//! panel of open windows goes, and when the pointer has left it. Pure maths, so it's
//! tested here; the windows themselves are listed by the app.

/// The hot spots, in the order the settings show them.
pub const SPOTS: [&str; 7] = ["top-left", "top", "top-right", "left", "right", "bottom-left", "bottom-right"];

/// A rectangle on the screen (any unit, as long as everything uses the same one).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Rect {
    pub fn new(x: f64, y: f64, w: f64, h: f64) -> Rect {
        Rect { x, y, w, h }
    }
    pub fn right(&self) -> f64 {
        self.x + self.w
    }
    pub fn bottom(&self) -> f64 {
        self.y + self.h
    }
    pub fn contains(&self, px: f64, py: f64) -> bool {
        px >= self.x && px < self.right() && py >= self.y && py < self.bottom()
    }
    /// The same rectangle, `by` bigger on every side.
    pub fn grow(&self, by: f64) -> Rect {
        Rect { x: self.x - by, y: self.y - by, w: self.w + 2.0 * by, h: self.h + 2.0 * by }
    }
}

pub fn is_spot(spot: &str) -> bool {
    SPOTS.contains(&spot)
}

/// The spots in a setting: one ("top-left") or several, comma-separated
/// ("top-left,bottom-right"), in order, each once.
pub fn spot_list(spots: &str) -> Vec<&str> {
    let mut out: Vec<&str> = Vec::new();
    for s in spots.split(',').map(str::trim) {
        if is_spot(s) && !out.contains(&s) {
            out.push(s);
        }
    }
    out
}

/// Which of `spots` the pointer is resting in, if any.
pub fn spot_at<'a>(spots: &'a str, screen: Rect, px: f64, py: f64, tol: f64) -> Option<&'a str> {
    spot_list(spots).into_iter().find(|s| in_spot(s, screen, px, py, tol))
}

/// Is the pointer at (`px`, `py`) in `spot` of `screen`? `tol` is how near the very edge
/// counts. Edge spots only count in the middle half of that edge, so the corners, the
/// scroll bars' ends and the browser tabs stay free.
pub fn in_spot(spot: &str, screen: Rect, px: f64, py: f64, tol: f64) -> bool {
    if !screen.contains(px, py) {
        return false;
    }
    let left = px <= screen.x + tol;
    let right = px >= screen.right() - 1.0 - tol;
    let top = py <= screen.y + tol;
    let bottom = py >= screen.bottom() - 1.0 - tol;
    let mid_y = py >= screen.y + screen.h * 0.25 && py <= screen.y + screen.h * 0.75;
    let mid_x = px >= screen.x + screen.w * 0.25 && px <= screen.x + screen.w * 0.75;
    match spot {
        "top-left" => top && left,
        "top-right" => top && right,
        "bottom-left" => bottom && left,
        "bottom-right" => bottom && right,
        "left" => left && mid_y,
        "right" => right && mid_y,
        "top" => top && mid_x,
        _ => false,
    }
}

/// Where the panel goes for `spot`: inside the work area `work`, `gap` away from its edges
/// (so the very corner stays free for whatever the user meant to click there), shrunk to
/// fit a small screen. Any other spot ("center") puts it in the middle (opened with a
/// shortcut).
pub fn panel_rect(spot: &str, work: Rect, px: f64, py: f64, w: f64, h: f64, gap: f64) -> Rect {
    let w = w.min(work.w - 2.0 * gap);
    let h = h.min(work.h - 2.0 * gap);
    let min_x = work.x + gap;
    let max_x = (work.right() - w - gap).max(min_x);
    let min_y = work.y + gap;
    let max_y = (work.bottom() - h - gap).max(min_y);
    let x = match spot {
        "top-left" | "left" | "bottom-left" => min_x,
        "top-right" | "right" | "bottom-right" => max_x,
        "top" => (px - w / 2.0).clamp(min_x, max_x),
        _ => (work.x + (work.w - w) / 2.0).clamp(min_x, max_x),
    };
    let y = match spot {
        "top-left" | "top-right" | "top" => min_y,
        "bottom-left" | "bottom-right" => max_y,
        "left" | "right" => (py - h / 2.0).clamp(min_y, max_y),
        _ => (work.y + (work.h - h) / 3.0).clamp(min_y, max_y),
    };
    Rect { x, y, w, h }
}

/// The panel's height for `rows` windows: header, rows and footer, never taller than `max`.
pub fn panel_height(rows: usize, head: f64, row: f64, foot: f64, max: f64) -> f64 {
    (head + row * rows.max(1) as f64 + foot).min(max)
}

/// While the panel is open: is the pointer still with it? It stays while the pointer is
/// over the panel (with some slack around it) or still in the hot spot.
pub fn still_there(panel: Rect, slack: f64, in_hot_spot: bool, px: f64, py: f64) -> bool {
    in_hot_spot || panel.grow(slack).contains(px, py)
}

/// Decides when the panel opens: the pointer has to rest in the spot for `delay_ms`
/// without a mouse button held (dragging a window into a corner isn't a request).
#[derive(Debug, Default)]
pub struct Dwell {
    since: Option<u64>,
    /// After it opened, the pointer has to leave the spot before it can open again.
    spent: bool,
}

impl Dwell {
    /// Feed one look at the pointer (`now` in ms). True once: the moment to open.
    pub fn step(&mut self, in_spot: bool, button_down: bool, now: u64, delay_ms: u64) -> bool {
        if !in_spot {
            self.since = None;
            self.spent = false;
            return false;
        }
        if self.spent {
            return false;
        }
        if button_down {
            self.since = None;
            return false;
        }
        let since = *self.since.get_or_insert(now);
        if now.saturating_sub(since) >= delay_ms {
            self.spent = true;
            self.since = None;
            return true;
        }
        false
    }

    /// The panel was opened another way, or closed while the pointer is still in the spot.
    pub fn spend(&mut self) {
        self.spent = true;
        self.since = None;
    }
}

/// Window titles often end with the app's name ("Inbox - Outlook"); the panel shows
/// the app on its own line, so drop it from the title when it's there.
pub fn short_title(title: &str, app: &str) -> String {
    let t = title.trim();
    let a = app.trim();
    if a.is_empty() {
        return t.to_string();
    }
    for sep in [" - ", " — ", " – ", " | "] {
        if let Some(rest) = t.strip_suffix(a).and_then(|r| r.strip_suffix(sep)) {
            if !rest.trim().is_empty() {
                return rest.trim().to_string();
            }
        }
    }
    t.to_string()
}

/// What a window's frame becomes so it stops at the Cat Dock, if it has to change: the room
/// is kept along `edge` ("bottom", "left", "right"), `room` points deep, on a screen
/// (sx, sy, sw, sh) whose free part starts `top` points down (under the menu bar). Only the
/// windows that were put against that side (maximized, filled, tiled, snapped to the edge)
/// move; a window you dragged partly over the dock stays where you put it.
pub fn fit_to_room(f: (f64, f64, f64, f64), screen: (f64, f64, f64, f64), top: f64, edge: &str, room: f64) -> Option<(f64, f64, f64, f64)> {
    let (x, y, w, h) = f;
    let (sx, sy, sw, sh) = screen;
    if x + w <= sx + 1.0 || x >= sx + sw - 1.0 || y >= sy + sh - 1.0 {
        return None; // on another screen
    }
    const NEAR: f64 = 3.0;
    let full_top = y <= sy + top + 8.0;
    let full_width = x <= sx + NEAR && x + w >= sx + sw - NEAR;
    let fitted = match edge {
        "left" => {
            let limit = sx + room;
            let against = x <= sx + NEAR && (full_top || full_width || y + h >= sy + sh - NEAR);
            (x < limit - 1.0 && against).then(|| (limit, y, w - (limit - x), h))
        }
        "right" => {
            let limit = sx + sw - room;
            let against = (x + w - (sx + sw)).abs() <= NEAR && (full_top || full_width || y + h >= sy + sh - NEAR);
            (x + w > limit + 1.0 && against).then(|| (x, y, limit - x, h))
        }
        _ => {
            let limit = sy + sh - room;
            let bottom = y + h;
            let against = full_top || (bottom - (sy + sh)).abs() <= NEAR;
            (bottom > limit + 1.0 && against).then(|| (x, y, w, limit - y))
        }
    }?;
    (fitted.2 >= 160.0 && fitted.3 >= 120.0).then_some(fitted)
}

/// Where the panel goes when its key brings it up beside the pointer: on whichever side of
/// the pointer has more room, across and up or down, so it opens toward the open part of the
/// screen (pointer near the bottom right: up and to the left). Each way is tried in turn,
/// roomiest first; the first that fits whole wins, else the one that shows the most of it,
/// pushed inside the work area. Returns the panel and the corner it grows out of ("top-left":
/// its top left corner is at the pointer).
pub fn near_rect(work: Rect, px: f64, py: f64, w: f64, h: f64, gap: f64) -> (Rect, &'static str) {
    let room_r = work.right() - px;
    let room_l = px - work.x;
    let room_d = work.bottom() - py;
    let room_u = py - work.y;
    let right_first = room_r >= room_l;
    let down_first = room_d >= room_u;
    let xs = if right_first { [true, false] } else { [false, true] };
    let ys = if down_first { [true, false] } else { [false, true] };
    let mut best: Option<(f64, Rect, &'static str)> = None;
    for &down in &ys {
        for &right in &xs {
            let at = corner_name(down, right);
            let raw = place_raw(px, py, w, h, gap, down, right);
            let seen = overlap(raw, work);
            let whole = seen >= w * h - 0.5;
            if whole {
                return (raw, at);
            }
            if best.is_none_or(|b| seen > b.0 + 0.5) {
                best = Some((seen, raw, at));
            }
        }
    }
    let (_, _, at) = best.unwrap_or((0.0, Rect::new(px, py, w, h), "top-left"));
    (near_place(at, work, px, py, w, h, gap), at)
}

/// The panel at the pointer with its `at` corner there (see `near_rect`), pushed inside
/// the work area if it doesn't fit.
pub fn near_place(at: &str, work: Rect, px: f64, py: f64, w: f64, h: f64, gap: f64) -> Rect {
    let w = w.min(work.w - 2.0 * gap).max(1.0);
    let h = h.min(work.h - 2.0 * gap).max(1.0);
    let down = !at.starts_with("bottom");
    let right = !at.ends_with("right");
    let r = place_raw(px, py, w, h, gap, down, right);
    let min_x = work.x + gap;
    let max_x = (work.right() - w - gap).max(min_x);
    let min_y = work.y + gap;
    let max_y = (work.bottom() - h - gap).max(min_y);
    Rect { x: r.x.clamp(min_x, max_x), y: r.y.clamp(min_y, max_y), w, h }
}

fn corner_name(down: bool, right: bool) -> &'static str {
    match (down, right) {
        (true, true) => "top-left",
        (true, false) => "top-right",
        (false, true) => "bottom-left",
        (false, false) => "bottom-right",
    }
}

fn place_raw(px: f64, py: f64, w: f64, h: f64, gap: f64, down: bool, right: bool) -> Rect {
    let x = if right { px + gap } else { px - gap - w };
    let y = if down { py + gap } else { py - gap - h };
    Rect { x, y, w, h }
}

fn overlap(a: Rect, b: Rect) -> f64 {
    let w = (a.right().min(b.right()) - a.x.max(b.x)).max(0.0);
    let h = (a.bottom().min(b.bottom()) - a.y.max(b.y)).max(0.0);
    w * h
}

/// The key that brings the switcher up beside the pointer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Summon {
    Off,
    /// The Windows key pressed and let go on its own.
    LoneWin,
    /// A key with exactly these modifiers held (`FAMILY_*` bits) and no others.
    Combo { mods: u8, vk: u8 },
}

pub const FAMILY_CTRL: u8 = 1;
pub const FAMILY_SHIFT: u8 = 2;
pub const FAMILY_ALT: u8 = 4;
/// The Windows key, or ⌘ on a Mac.
pub const FAMILY_META: u8 = 8;

/// The modifiers held (left and right bits, as the keyboard hooks keep them: Ctrl, Ctrl,
/// Shift, Shift, Alt, Alt, Win/⌘, Win/⌘) as families: left or right doesn't matter.
pub fn families(held: u8) -> u8 {
    let mut f = 0;
    if held & 0b0000_0011 != 0 {
        f |= FAMILY_CTRL;
    }
    if held & 0b0000_1100 != 0 {
        f |= FAMILY_SHIFT;
    }
    if held & 0b0011_0000 != 0 {
        f |= FAMILY_ALT;
    }
    if held & 0b1100_0000 != 0 {
        f |= FAMILY_META;
    }
    f
}

/// The setting ("auto", "off", "win", "ctrl+space", "cmd+alt+space"…) as a key. "auto" is
/// the Windows key on Windows and ⌘ Space on a Mac. Names: ctrl/control, shift,
/// alt/option/opt, win/cmd/command/meta; keys: space, a–z, 0–9, f1–f12.
pub fn summon_of(setting: &str, mac: bool) -> Summon {
    let s = setting.trim().to_ascii_lowercase();
    match s.as_str() {
        "off" | "none" | "" => return Summon::Off,
        "auto" => return if mac { Summon::Combo { mods: FAMILY_META, vk: 0x20 } } else { Summon::LoneWin },
        "win" | "windows" => return if mac { Summon::Off } else { Summon::LoneWin },
        _ => {}
    }
    let parts: Vec<&str> = s.split('+').map(str::trim).filter(|p| !p.is_empty()).collect();
    let Some((key, mods)) = parts.split_last() else { return Summon::Off };
    let mut m = 0u8;
    for p in mods {
        m |= match *p {
            "ctrl" | "control" => FAMILY_CTRL,
            "shift" => FAMILY_SHIFT,
            "alt" | "option" | "opt" => FAMILY_ALT,
            "win" | "cmd" | "command" | "meta" => FAMILY_META,
            _ => return Summon::Off,
        };
    }
    let vk = match *key {
        "space" => 0x20,
        k if k.len() == 1 && k.as_bytes()[0].is_ascii_alphanumeric() => k.as_bytes()[0].to_ascii_uppercase(),
        k if k.starts_with('f') => match k[1..].parse::<u8>() {
            Ok(n @ 1..=12) => 0x6F + n,
            _ => return Summon::Off,
        },
        _ => return Summon::Off,
    };
    // A plain letter with no modifier would take that letter away from typing.
    if m == 0 && vk != 0x20 && !(0x70..=0x7B).contains(&vk) {
        return Summon::Off;
    }
    if m == 0 && vk == 0x20 {
        return Summon::Off;
    }
    Summon::Combo { mods: m, vk }
}

#[cfg(test)]
mod tests {

    #[test]
    fn several_spots_at_once() {
        let scr = Rect::new(0.0, 0.0, 1000.0, 800.0);
        assert_eq!(spot_list("top-left, bottom-right,nowhere,top-left"), vec!["top-left", "bottom-right"]);
        assert_eq!(spot_at("top-left,bottom-right", scr, 999.0, 799.0, 2.0), Some("bottom-right"));
        assert_eq!(spot_at("top-left,bottom-right", scr, 0.0, 0.0, 2.0), Some("top-left"));
        assert_eq!(spot_at("top-left,bottom-right", scr, 500.0, 0.0, 2.0), None);
        assert_eq!(spot_at("top", scr, 500.0, 0.0, 2.0), Some("top"));
    }

    use super::*;

    #[test]
    fn maximized_windows_stop_at_the_cat_dock() {
        let screen = (0.0, 0.0, 1496.0, 967.0);
        // Zoomed to the whole free screen: it stops at the bar.
        assert_eq!(fit_to_room((0.0, 37.0, 1496.0, 930.0), screen, 37.0, "bottom", 70.0), Some((0.0, 37.0, 1496.0, 860.0)));
        // A left-half tile, too.
        assert_eq!(fit_to_room((0.0, 37.0, 748.0, 930.0), screen, 37.0, "bottom", 70.0), Some((0.0, 37.0, 748.0, 860.0)));
        // A bottom-half tile keeps its top and loses the bar's room.
        assert_eq!(fit_to_room((0.0, 502.0, 1496.0, 465.0), screen, 37.0, "bottom", 70.0), Some((0.0, 502.0, 1496.0, 395.0)));
        // Already clear of the bar: nothing to do.
        assert_eq!(fit_to_room((0.0, 37.0, 1496.0, 860.0), screen, 37.0, "bottom", 70.0), None);
        // A window dragged partly over the bar stays where it was put.
        assert_eq!(fit_to_room((300.0, 400.0, 700.0, 540.0), screen, 37.0, "bottom", 70.0), None);
        // A window on another screen is left alone.
        assert_eq!(fit_to_room((1496.0, 0.0, 1920.0, 1080.0), screen, 37.0, "bottom", 70.0), None);
        // The bar on the left: a maximized window starts after it.
        assert_eq!(fit_to_room((0.0, 37.0, 1496.0, 930.0), screen, 37.0, "left", 70.0), Some((70.0, 37.0, 1426.0, 930.0)));
        assert_eq!(fit_to_room((0.0, 37.0, 1496.0, 930.0), screen, 37.0, "right", 70.0), Some((0.0, 37.0, 1426.0, 930.0)));
    }

    const SCREEN: Rect = Rect { x: 0.0, y: 0.0, w: 1920.0, h: 1080.0 };

    #[test]
    fn corners_count_only_at_the_very_corner() {
        assert!(in_spot("top-left", SCREEN, 0.0, 0.0, 2.0));
        assert!(in_spot("top-left", SCREEN, 2.0, 1.0, 2.0));
        assert!(!in_spot("top-left", SCREEN, 3.0, 0.0, 2.0));
        assert!(!in_spot("top-left", SCREEN, 0.0, 40.0, 2.0));
        assert!(in_spot("top-right", SCREEN, 1919.0, 0.0, 2.0));
        assert!(in_spot("bottom-right", SCREEN, 1919.0, 1079.0, 2.0));
        assert!(in_spot("bottom-left", SCREEN, 0.0, 1079.0, 2.0));
        assert!(!in_spot("bottom-left", SCREEN, 0.0, 1000.0, 2.0));
    }

    #[test]
    fn edges_count_in_their_middle_half() {
        assert!(in_spot("left", SCREEN, 0.0, 540.0, 1.0));
        assert!(!in_spot("left", SCREEN, 0.0, 100.0, 1.0));
        assert!(!in_spot("left", SCREEN, 5.0, 540.0, 1.0));
        assert!(in_spot("right", SCREEN, 1919.0, 600.0, 1.0));
        assert!(in_spot("top", SCREEN, 960.0, 0.0, 1.0));
        assert!(!in_spot("top", SCREEN, 100.0, 0.0, 1.0));
    }

    #[test]
    fn a_second_screen_has_its_own_corners() {
        let second = Rect::new(1920.0, -200.0, 2560.0, 1440.0);
        assert!(in_spot("top-left", second, 1920.0, -200.0, 2.0));
        assert!(!in_spot("top-left", second, 10.0, 10.0, 2.0));
        assert!(!in_spot("nowhere", second, 1920.0, -200.0, 2.0));
    }

    #[test]
    fn the_panel_sits_by_its_spot_and_leaves_the_corner_free() {
        let work = Rect::new(0.0, 0.0, 1920.0, 1040.0);
        let at = |spot: &str, px: f64, py: f64| {
            let r = panel_rect(spot, work, px, py, 320.0, 400.0, 8.0);
            assert_eq!((r.w, r.h), (320.0, 400.0));
            (r.x, r.y)
        };
        assert_eq!(at("top-left", 0.0, 0.0), (8.0, 8.0));
        assert_eq!(at("top-right", 1919.0, 0.0), (1592.0, 8.0));
        assert_eq!(at("bottom-left", 0.0, 1079.0), (8.0, 632.0));
        assert_eq!(at("left", 0.0, 500.0), (8.0, 300.0));
        assert_eq!(at("top", 960.0, 0.0), (800.0, 8.0));
        // Near the end of an edge it stays on screen.
        assert_eq!(at("right", 1919.0, 1030.0), (1592.0, 632.0));
        // Opened with a shortcut: in the middle, a bit above centre.
        let (x, y) = at("center", 5.0, 5.0);
        assert_eq!(x, 800.0);
        assert!(y > 8.0 && y < 320.0);
    }

    #[test]
    fn a_tiny_screen_still_gets_a_panel_inside_it() {
        let work = Rect::new(0.0, 0.0, 300.0, 200.0);
        let r = panel_rect("bottom-right", work, 299.0, 199.0, 320.0, 400.0, 8.0);
        assert_eq!(r, Rect::new(8.0, 8.0, 284.0, 184.0));
    }

    #[test]
    fn height_grows_with_rows_up_to_a_limit() {
        assert_eq!(panel_height(0, 50.0, 44.0, 30.0, 600.0), 124.0);
        assert_eq!(panel_height(3, 50.0, 44.0, 30.0, 600.0), 212.0);
        assert_eq!(panel_height(40, 50.0, 44.0, 30.0, 600.0), 600.0);
    }

    #[test]
    fn the_pointer_can_wander_a_little() {
        let panel = Rect::new(8.0, 8.0, 320.0, 300.0);
        assert!(still_there(panel, 24.0, false, 340.0, 100.0));
        assert!(!still_there(panel, 24.0, false, 400.0, 100.0));
        assert!(still_there(panel, 24.0, true, 900.0, 900.0));
    }

    #[test]
    fn it_opens_after_resting_once_per_visit() {
        let mut d = Dwell::default();
        assert!(!d.step(true, false, 1000, 150));
        assert!(!d.step(true, false, 1100, 150));
        assert!(d.step(true, false, 1160, 150));
        // Still in the corner: not again.
        assert!(!d.step(true, false, 2000, 150));
        // Leave and come back: again.
        assert!(!d.step(false, false, 2100, 150));
        assert!(!d.step(true, false, 2200, 150));
        assert!(d.step(true, false, 2400, 150));
    }

    #[test]
    fn dragging_into_the_corner_does_not_open_it() {
        let mut d = Dwell::default();
        assert!(!d.step(true, true, 0, 100));
        assert!(!d.step(true, true, 500, 100));
        // Let go there: the rest starts now.
        assert!(!d.step(true, false, 600, 100));
        assert!(d.step(true, false, 700, 100));
    }

    #[test]
    fn instant_when_there_is_no_delay() {
        let mut d = Dwell::default();
        assert!(d.step(true, false, 5, 0));
    }

    #[test]
    fn spent_waits_for_the_pointer_to_leave() {
        let mut d = Dwell::default();
        d.spend();
        assert!(!d.step(true, false, 0, 0));
        assert!(!d.step(false, false, 10, 0));
        assert!(d.step(true, false, 20, 0));
    }

    #[test]
    fn titles_lose_the_app_name() {
        assert_eq!(short_title("Inbox - Outlook", "Outlook"), "Inbox");
        assert_eq!(short_title("Cat Key – Notepad", "Notepad"), "Cat Key");
        assert_eq!(short_title("Notepad", "Notepad"), "Notepad");
        assert_eq!(short_title("Untitled | Figma", "Figma"), "Untitled");
        assert_eq!(short_title("Report.docx", "Word"), "Report.docx");
        assert_eq!(short_title("  spaced  ", ""), "spaced");
    }

    #[test]
    fn near_opens_toward_the_room() {
        let work = Rect::new(0.0, 0.0, 1920.0, 1040.0);
        // Top left of the screen: down and to the right.
        let (r, at) = near_rect(work, 200.0, 150.0, 344.0, 500.0, 10.0);
        assert_eq!(at, "top-left");
        assert_eq!((r.x, r.y), (210.0, 160.0));
        // Bottom right: up and to the left.
        let (r, at) = near_rect(work, 1700.0, 900.0, 344.0, 500.0, 10.0);
        assert_eq!(at, "bottom-right");
        assert_eq!((r.right(), r.bottom()), (1690.0, 890.0));
        // Right of the middle, near the top: down and to the left.
        let (_, at) = near_rect(work, 1200.0, 100.0, 344.0, 500.0, 10.0);
        assert_eq!(at, "top-right");
        // Below the middle: up (the roomier way), and it fits whole there.
        let (r, at) = near_rect(work, 1000.0, 560.0, 344.0, 520.0, 10.0);
        assert_eq!(at, "bottom-right");
        assert_eq!(r.y, 30.0);
        // Only a little more room above than below, but not enough for all of it: below.
        let (r, at) = near_rect(work, 1000.0, 530.0, 344.0, 520.0, 10.0);
        assert!(at.starts_with("bottom"), "{at}");
        assert!(r.y >= 0.0);
        let (r, at) = near_rect(work, 300.0, 540.0, 344.0, 600.0, 10.0);
        assert!(r.y >= 0.0 && r.bottom() <= 1040.0, "{r:?} {at}");
    }

    #[test]
    fn near_squeezes_in_when_nothing_fits() {
        let work = Rect::new(0.0, 0.0, 800.0, 600.0);
        let (r, _) = near_rect(work, 400.0, 300.0, 344.0, 580.0, 10.0);
        assert!(r.x >= 10.0 && r.right() <= 790.0 && r.y >= 10.0 && r.bottom() <= 590.0, "{r:?}");
        // On a second screen to the left (negative x).
        let work = Rect::new(-1920.0, 0.0, 1920.0, 1080.0);
        let (r, at) = near_rect(work, -50.0, 1000.0, 344.0, 400.0, 10.0);
        assert_eq!(at, "bottom-right");
        assert!(r.x >= -1910.0 && r.right() <= -10.0);
    }

    #[test]
    fn summon_keys() {
        assert_eq!(summon_of("auto", false), Summon::LoneWin);
        assert_eq!(summon_of("auto", true), Summon::Combo { mods: FAMILY_META, vk: 0x20 });
        assert_eq!(summon_of("win", true), Summon::Off);
        assert_eq!(summon_of("off", false), Summon::Off);
        assert_eq!(summon_of("Ctrl+Space", false), Summon::Combo { mods: FAMILY_CTRL, vk: 0x20 });
        assert_eq!(summon_of("cmd+option+space", true), Summon::Combo { mods: FAMILY_META | FAMILY_ALT, vk: 0x20 });
        assert_eq!(summon_of("ctrl+alt+k", false), Summon::Combo { mods: FAMILY_CTRL | FAMILY_ALT, vk: b'K' });
        assert_eq!(summon_of("f9", false), Summon::Combo { mods: 0, vk: 0x78 });
        assert_eq!(summon_of("k", false), Summon::Off);
        assert_eq!(summon_of("space", false), Summon::Off);
        assert_eq!(summon_of("hyper+space", false), Summon::Off);
        assert_eq!(families(0b0100_0000), FAMILY_META);
        assert_eq!(families(0b0001_0010), FAMILY_CTRL | FAMILY_ALT);
    }
}
