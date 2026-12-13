//! Three fingers on a trackpad, read as Cat Key's Alt+Tab: slide sideways and the row comes
//! up and follows your fingers, one window per step; lift them and the one you're on is
//! picked. Up and down stay what Windows made them (all windows, the desktop).
//!
//! Positions are fractions of the trackpad (0 to 1), so every trackpad feels the same.

/// What a movement of the fingers means.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SwipeOut {
    /// The row comes up, a step this way (-1 left, 1 right).
    Begin(i32),
    /// One window further this way.
    Step(i32),
    /// The fingers lifted: switch to the one picked.
    End,
    /// Three fingers up: show every window.
    Up,
    /// Three fingers down: show the desktop.
    Down,
}

/// How far the fingers travel (in trackpad widths) before the row comes up, and for each
/// window after that.
pub const START: f32 = 0.045;
pub const STEP: f32 = 0.036;
/// Up and down need this much (in trackpad heights), and to be mostly vertical.
pub const VERTICAL: f32 = 0.16;

#[derive(Debug, Default)]
pub struct Swipe {
    /// Where the three fingers started (their middle), and where the last step was.
    start: Option<(f32, f32)>,
    anchor: f32,
    /// The row is up (a sideways swipe), or the swipe was already used (up/down done).
    row: bool,
    spent: bool,
}

impl Swipe {
    /// The fingers on the trackpad right now (their positions).
    pub fn feed(&mut self, fingers: &[(f32, f32)]) -> Vec<SwipeOut> {
        let mut out = Vec::new();
        // Fewer than two fingers left: the gesture is over.
        if fingers.len() < 2 {
            if self.row {
                out.push(SwipeOut::End);
            }
            *self = Self::default();
            return out;
        }
        if fingers.len() != 3 {
            // Two fingers on the way down or up: wait. Four or more: not ours.
            if fingers.len() > 3 && !self.row {
                self.start = None;
                self.spent = true;
            }
            return out;
        }
        let n = fingers.len() as f32;
        let x = fingers.iter().map(|f| f.0).sum::<f32>() / n;
        let y = fingers.iter().map(|f| f.1).sum::<f32>() / n;
        if self.spent {
            return out;
        }
        let Some((sx, sy)) = self.start else {
            self.start = Some((x, y));
            self.anchor = x;
            return out;
        };
        let (dx, dy) = (x - sx, y - sy);
        if !self.row {
            if dx.abs() >= START && dx.abs() > dy.abs() * 1.2 {
                let dir = if dx > 0.0 { 1 } else { -1 };
                self.row = true;
                self.anchor = sx + dir as f32 * START;
                out.push(SwipeOut::Begin(dir));
            } else if dy.abs() >= VERTICAL && dy.abs() > dx.abs() * 1.5 {
                self.spent = true;
                out.push(if dy < 0.0 { SwipeOut::Up } else { SwipeOut::Down });
            }
            return out;
        }
        // The row is up: every STEP of travel either way moves one window.
        while x - self.anchor >= STEP {
            self.anchor += STEP;
            out.push(SwipeOut::Step(1));
        }
        while self.anchor - x >= STEP {
            self.anchor -= STEP;
            out.push(SwipeOut::Step(-1));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn three(x: f32, y: f32) -> Vec<(f32, f32)> {
        vec![(x - 0.1, y), (x, y - 0.02), (x + 0.1, y)]
    }

    #[test]
    fn a_slide_brings_the_row_and_walks_it_and_lifting_picks() {
        let mut s = Swipe::default();
        let mut got = Vec::new();
        let mut x = 0.5;
        got.extend(s.feed(&three(x, 0.5)));
        while x < 0.5 + START + STEP * 2.0 + 0.01 {
            x += 0.01;
            got.extend(s.feed(&three(x, 0.5)));
        }
        // Back one.
        while x > 0.5 + START + STEP * 1.0 - 0.01 {
            x -= 0.01;
            got.extend(s.feed(&three(x, 0.5)));
        }
        got.extend(s.feed(&[]));
        assert_eq!(got, vec![SwipeOut::Begin(1), SwipeOut::Step(1), SwipeOut::Step(1), SwipeOut::Step(-1), SwipeOut::End]);
    }

    #[test]
    fn up_and_down_and_small_moves() {
        let mut s = Swipe::default();
        s.feed(&three(0.5, 0.6));
        assert_eq!(s.feed(&three(0.5, 0.4)), vec![SwipeOut::Up]);
        assert!(s.feed(&three(0.5, 0.2)).is_empty());
        assert!(s.feed(&[]).is_empty());
        s.feed(&three(0.5, 0.3));
        assert_eq!(s.feed(&three(0.52, 0.5)), vec![SwipeOut::Down]);
        s.feed(&[]);
        // A little wobble is nothing.
        s.feed(&three(0.5, 0.5));
        assert!(s.feed(&three(0.53, 0.52)).is_empty());
        assert!(s.feed(&[]).is_empty());
        // Four fingers aren't ours.
        let four = vec![(0.2, 0.5), (0.4, 0.5), (0.6, 0.5), (0.8, 0.5)];
        s.feed(&four);
        assert!(s.feed(&three(0.9, 0.5)).is_empty());
    }
}
