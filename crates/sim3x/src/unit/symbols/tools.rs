//! The signs in the titles of the tools.

use sim_glass::{Canvas, Point, Rect, Rgba8, Theme, pt};

const BRASS: Rgba8 = Rgba8::rgb(196, 146, 78);
const PAPER: Rgba8 = Rgba8::rgb(196, 220, 176);
const INK: Rgba8 = Rgba8::rgb(74, 104, 66);
const SEA: Rgba8 = Rgba8::rgb(34, 104, 168);
const LAND: Rgba8 = Rgba8::rgb(112, 178, 72);
const DISC: Rgba8 = Rgba8::rgb(70, 166, 222);
const DISC_DARK: Rgba8 = Rgba8::rgb(98, 92, 176);

/// What stands before the title of a tool.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Sign {
    /// A pair of scales.
    Scales,
    /// An open book.
    Book,
    /// The earth with a track over it.
    Track,
    /// A stack of discs.
    Discs,
}

/// Draws `sign`, `half` its size.
pub(crate) fn sign(c: &mut Canvas<'_>, at: Point, half: f32, sign: Sign) {
    let to = |x: f32, y: f32| pt(at.x + x * half, at.y + y * half);
    match sign {
        Sign::Scales => {
            c.line(to(0.0, -0.9), to(0.0, 0.8), 2.0, BRASS);
            c.line(to(-0.5, 0.85), to(0.5, 0.85), 2.0, BRASS);
            c.line(to(-0.9, -0.6), to(0.9, -0.6), 2.0, BRASS);
            for x in [-0.9_f32, 0.9] {
                let pan = [to(x - 0.4, 0.2), to(x, -0.6), to(x + 0.4, 0.2)];
                c.path(&pan, 1.0, BRASS);
                c.line(to(x - 0.45, 0.25), to(x + 0.45, 0.25), 2.5, BRASS);
            }
        }
        Sign::Book => {
            let left = [to(-1.0, -0.7), to(-0.1, 0.2), to(-0.1, 0.9), to(-1.0, 0.1)];
            let right = [to(-0.1, 0.2), to(1.0, -0.1), to(1.0, 0.6), to(-0.1, 0.9)];
            for side in [left, right] {
                c.polygon(&side, PAPER);
                c.outline(&side, 1.0, INK);
            }
            for down in [0.25_f32, 0.5] {
                c.line(to(-0.85, down - 0.7), to(-0.2, down), 1.0, INK);
                c.line(to(0.1, down), to(0.9, down - 0.25), 1.0, INK);
            }
        }
        Sign::Track => {
            c.disc(at, half * 0.95, SEA);
            let land = [to(-0.7, -0.3), to(0.0, -0.8), to(0.3, 0.0), to(-0.3, 0.6)];
            c.polygon(&land, LAND);
            let track = [to(-0.6, 0.5), to(0.0, 0.1), to(0.2, -0.3), to(0.8, -0.4)];
            c.path(&track, 2.0, Theme::WHITE);
        }
        Sign::Discs => {
            for (row, colour) in [DISC, DISC_DARK, DISC, DISC_DARK].into_iter().enumerate() {
                let top = -0.95 + row as f32 * 0.48;
                let from = to(-0.8, top);
                let plate = Rect::new(from.x, from.y, half * 1.6, half * 0.42);
                c.rounded(plate, half * 0.2, Some(colour), None);
            }
        }
    }
}
