//! The signs in the titles of the setup: a wrench before what is set up.

use std::f32::consts::{FRAC_1_SQRT_2, TAU};

use sim_glass::{Canvas, Rgba8, Theme};

use super::spot::Spot;

const STEEL: Rgba8 = Rgba8::rgb(190, 190, 192);
const GOLD: Rgba8 = Rgba8::rgb(214, 154, 40);
const DIAL: Rgba8 = Rgba8::rgb(230, 243, 248);
const POINTS: Rgba8 = Rgba8::rgb(104, 48, 140);
const NEEDLE: Rgba8 = Rgba8::rgb(250, 118, 12);
const LINK: [Rgba8; 2] = [Rgba8::rgb(72, 184, 246), Rgba8::rgb(24, 116, 178)];

/// A wrench from the middle of its ring to that of its jaw, each with its radius. What is
/// between the jaws has the colour `gap`.
fn wrench(c: &mut Canvas<'_>, spot: Spot, ring: [f32; 3], jaw: [f32; 3], gap: Rgba8) {
    let [[rx, ry, small], [jx, jy, large]] = [ring, jaw];
    let shaft = [[rx, ry], [jx, jy]];
    spot.line(c, (small * 1.1 + 2.0, Theme::BLACK), shaft);
    spot.disc(c, Theme::BLACK, [jx, jy, large + 1.0]);
    spot.line(c, (small * 1.1, STEEL), shaft);
    spot.disc(c, STEEL, ring);
    spot.disc(c, Theme::BLACK, [rx, ry, small * 0.46]);
    spot.disc(c, STEEL, jaw);
    let out = (large + 0.6) * FRAC_1_SQRT_2;
    spot.line(c, (large * 0.72, gap), [[jx, jy], [jx + out, jy - out]]);
}

/// A compass rose with its needle, and the wrench over it.
pub(super) fn compass(c: &mut Canvas<'_>, spot: Spot) {
    const AT: [f32; 2] = [5.5, 0.3];
    let [x, y] = AT;
    spot.disc(c, GOLD, [x, y, 14.3]);
    spot.disc(c, DIAL, [x, y, 11.9]);
    // Its letters are a few strokes at this size: E and S, for the wrench covers the others.
    let right = x + 8.3;
    for row in [-2.0, 0.0, 2.0] {
        spot.line(c, (0.9, POINTS), [[right, y + row], [right + 2.2, y + row]]);
    }
    spot.line(c, (0.9, POINTS), [[right, y - 2.4], [right, y + 2.4]]);
    let low = y + 9.4;
    let letter = [
        [x + 1.3, low - 1.9],
        [x - 1.2, low - 1.5],
        [x + 1.2, low + 0.8],
        [x - 1.3, low + 1.8],
    ];
    spot.line(c, (0.9, POINTS), letter);
    for side in [-1.0, 1.0] {
        let [near, far] = [5.9, 7.4].map(|along| [x + side * along, y + along]);
        spot.line(c, (0.8, POINTS), [near, far]);
    }
    let needle = [[x + 0.6, y - 2.2], [x + 7.7, y - 6.1], [x + 2.2, y + 0.4]];
    spot.fill(c, NEEDLE, needle);
    spot.disc(c, GOLD, [x, y, 1.9]);
    wrench(c, spot, [-15.1, 4.2, 4.7], [3.4, -9.3, 5.8], DIAL);
}

/// The sign of the radio link to the crew's own devices, and the wrench beside it.
pub(super) fn link(c: &mut Canvas<'_>, spot: Spot) {
    const AT: [f32; 2] = [10.4, 2.3];
    let [x, y] = AT;
    let oval = |part: f32| {
        core::array::from_fn::<[f32; 2], 28, _>(|place| {
            let (sin, cos) = (place as f32 / 28.0 * TAU).sin_cos();
            [x + cos * 8.3 * part, y + sin * 12.7 * part]
        })
    };
    let [edge, ground] = LINK;
    spot.fill(c, edge, oval(1.0));
    spot.fill(c, ground, oval(0.9));
    let rune = [
        [x - 4.6, y - 4.4],
        [x + 4.6, y + 4.8],
        [x, y + 9.0],
        [x, y - 9.0],
        [x + 4.6, y - 4.8],
        [x - 4.6, y + 4.4],
    ];
    spot.line(c, (1.6, Theme::WHITE), rune);
    wrench(c, spot, [-15.0, 0.7, 3.9], [0.0, -10.7, 4.6], Theme::WINDOW);
}
