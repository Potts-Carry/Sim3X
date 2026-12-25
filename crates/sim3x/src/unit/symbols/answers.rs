//! The signs on the buttons that say what becomes of a plan that has come in.

use sim_glass::{Canvas, Rect, Rgba8, Theme};

use sim3x_avionics::suite::fms::Answer;

use super::spot::Spot;

const STEEL: Rgba8 = Rgba8::rgb(138, 170, 185);
const PAPER: Rgba8 = Rgba8::rgb(232, 232, 236);
const BENEATH: Rgba8 = Rgba8::rgb(176, 178, 186);
const BOARD: Rgba8 = Rgba8::rgb(20, 150, 205);
const WIRE: Rgba8 = Rgba8::rgb(24, 26, 28);
const VIOLET: Rgba8 = Rgba8::rgb(160, 88, 190);
const BLUE: Rgba8 = Rgba8::rgb(14, 164, 208);
const LEG: Rgba8 = Rgba8::rgb(232, 64, 156);
const LATER: Rgba8 = Rgba8::rgb(190, 184, 190);

/// Draws the sign of `answer` on its `button`.
pub(crate) fn answer(c: &mut Canvas<'_>, button: Rect, answer: Answer) {
    let spot = Spot {
        at: sim_glass::pt(button.x, button.y),
        scale: 1.0,
    };
    match answer {
        Answer::Ignore => refused(c, spot),
        Answer::Store => kept(c, spot),
        Answer::Activate => flown(c, spot),
    }
}

/// A ring with a bar across it.
fn refused(c: &mut Canvas<'_>, spot: Spot) {
    c.ring(spot.to(60.0, 37.0), 11.8, 4.6, STEEL);
    spot.line(c, (4.6, STEEL), [[51.7, 28.7], [68.3, 45.3]]);
}

/// A pad on its board, with three points of a route.
fn kept(c: &mut Canvas<'_>, spot: Spot) {
    let board = [[79.5, 23.0], [82.0, 58.5], [72.0, 58.5], [76.0, 33.0]];
    spot.fill(c, BOARD, board);
    let below = [[49.0, 18.0], [80.0, 22.0], [72.0, 60.5], [42.0, 56.5]];
    spot.fill(c, BENEATH, below);
    let sheet = [[47.6, 16.6], [78.6, 20.6], [71.0, 57.0], [38.4, 53.0]];
    spot.fill(c, PAPER, sheet);
    for ring in 0..7_u8 {
        let along = f32::from(ring) / 6.0;
        let foot = [49.0 + 28.6 * along, 18.6 + 3.7 * along];
        spot.line(c, (1.8, WIRE), [foot, [foot[0] + 1.6, foot[1] - 5.0]]);
    }
    for (row, sign) in [VIOLET, BLUE, VIOLET].into_iter().enumerate() {
        let down = row as f32;
        let [x, y] = [51.0 - 2.4 * down, 26.0 + 9.7 * down];
        spot.line(c, (2.2, WIRE), [[x, y], [x + 13.0, y + 1.7]]);
        spot.disc(c, sign, [x + 19.4, y + 2.6, 3.8]);
    }
}

/// An aircraft on the first leg of a route.
fn flown(c: &mut Canvas<'_>, spot: Spot) {
    let [from, turn, to] = [[26.0, 55.0], [73.0, 28.5], [93.0, 56.0]];
    spot.line(c, (3.6, LATER), [turn, to]);
    spot.line(c, (4.2, LEG), [from, turn]);
    spot.disc(c, VIOLET, [from[0], from[1], 4.8]);
    spot.disc(c, BLUE, [to[0], to[1], 4.0]);
    spot.fill(c, BLUE, [[73.0, 23.0], [79.0, 31.5], [67.0, 31.5]]);
    let wing = [[36.0, 13.5], [40.5, 14.5], [58.5, 45.0], [55.0, 48.5]];
    spot.fill(c, BENEATH, wing);
    let wing = [[36.0, 13.5], [39.0, 13.0], [57.0, 42.0], [53.0, 46.0]];
    spot.fill(c, PAPER, wing);
    spot.fill(
        c,
        PAPER,
        [[26.5, 31.5], [29.0, 32.0], [36.5, 45.5], [33.8, 46.5]],
    );
    let body = [
        [65.0, 19.5],
        [60.5, 19.5],
        [49.0, 24.5],
        [29.0, 38.5],
        [30.5, 40.5],
        [53.0, 31.0],
        [62.0, 24.5],
    ];
    spot.fill(c, Theme::WHITE, body);
    spot.line(c, (1.6, WIRE), [[57.6, 22.2], [59.0, 24.6]]);
}
