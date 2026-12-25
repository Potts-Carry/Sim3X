//! The signs on the buttons of the main menu and of the tools, as large as they stand there.

use std::f32::consts::FRAC_PI_4;

use sim_glass::{Canvas, PageCaps, Rgba8, Theme};

use super::super::style::bold;
use super::spot::Spot;

const STEEL: Rgba8 = Rgba8::rgb(196, 200, 204);
const DARK: Rgba8 = Rgba8::rgb(84, 88, 92);
const PALE: Rgba8 = Rgba8::rgb(232, 238, 242);
const GOLD: Rgba8 = Rgba8::rgb(226, 162, 44);
const TEAL: Rgba8 = Rgba8::rgb(0, 96, 106);
const NUMBER: Rgba8 = Rgba8::rgb(0, 214, 226);
const RAY: Rgba8 = Rgba8::rgb(40, 184, 220);
const ECHO: Rgba8 = Rgba8::rgb(0, 224, 24);

/// The mast of a radio before the sky, with the number of the set.
pub(super) fn com(c: &mut Canvas<'_>, spot: Spot, number: u8) {
    spot.disc(c, TEAL, [-7.0, -8.0, 16.0]);
    spot.disc(c, TEAL, [17.0, -5.0, 8.0]);
    let mast = [[-24.0, 23.6], [3.4, 23.0], [15.0, -24.0]];
    spot.line(c, (4.0, Theme::BLACK), [[-24.0, 23.6], [15.0, -24.0]]);
    spot.line(c, (4.0, Theme::BLACK), [[3.4, 23.0], [15.0, -24.0]]);
    spot.fill(c, PALE, mast);
    figure(c, spot, number);
}

/// The sign of a VOR on the map, with the number of the receiver.
pub(super) fn nav(c: &mut Canvas<'_>, spot: Spot, number: u8) {
    let corners = core::array::from_fn::<[f32; 2], 7, _>(|corner| {
        let (sin, cos) = (corner as f32 * 60.0 + 30.0).to_radians().sin_cos();
        [-6.0 + sin * 17.0, -4.0 - cos * 17.0]
    });
    spot.line(c, (3.4, PALE), corners);
    spot.disc(c, PALE, [-6.0, -4.0, 4.0]);
    figure(c, spot, number);
}

fn figure(c: &mut Canvas<'_>, spot: Spot, number: u8) {
    let style = bold(PageCaps::VALUE, NUMBER);
    c.text(spot.to(17.0, 14.6), style, &number.to_string());
}

/// A headset with its microphone.
pub(super) fn headset(c: &mut Canvas<'_>, spot: Spot) {
    spot.arc(c, (4.6, STEEL), [0.0, 0.0, 21.0], [-100.0, 200.0]);
    for side in [-1.0, 1.0] {
        spot.oval(c, DARK, [side * 20.0, 7.0], [7.4, 12.0]);
        spot.oval(c, STEEL, [side * 22.0, 7.0], [4.4, 10.0]);
    }
    let boom = [[-20.0, 16.0], [-14.0, 24.0], [-2.0, 26.0]];
    spot.line(c, (2.4, STEEL), boom);
    spot.disc(c, PALE, [0.0, 26.0, 4.0]);
}

/// The sweep of a radar with what answers it.
pub(super) fn sweep(c: &mut Canvas<'_>, spot: Spot) {
    let foot = [0.0, 24.6];
    let [x, y] = foot;
    for ring in 1..=4_u8 {
        let place = [x, y, f32::from(ring) * 12.4];
        spot.arc(c, (1.6, STEEL), place, [-61.0, 122.0]);
    }
    for side in [-1.0, 1.0] {
        let far = [x + side * 43.4, y - 24.0];
        spot.line(c, (1.6, Rgba8::rgb(70, 130, 130)), [foot, far]);
    }
    spot.line(c, (4.6, ECHO), [foot, [8.0, 2.0]]);
    for echo in [
        [2.4, 6.0, 5.0],
        [6.0, -3.6, 4.4],
        [3.0, -8.6, 3.4],
        [16.4, -16.0, 5.0],
        [13.0, -9.0, 2.8],
        [21.0, -13.0, 2.4],
    ] {
        spot.disc(c, ECHO, echo);
    }
}

/// The autopilot by its letters, round `middle`. They are strokes, for before a title they
/// are smaller than any lettering.
pub(super) fn letters(c: &mut Canvas<'_>, spot: Spot, [x, y]: [f32; 2]) {
    let stroke = (4.8, PALE);
    let legs = [
        [x - 21.6, y + 11.0],
        [x - 12.0, y - 9.4],
        [x - 2.4, y + 11.0],
    ];
    spot.line(c, stroke, legs);
    spot.line(c, (4.0, PALE), [[x - 18.0, y + 5.0], [x - 6.0, y + 5.0]]);
    let bow = [
        [x + 5.6, y + 11.0],
        [x + 5.6, y - 8.8],
        [x + 13.6, y - 8.8],
        [x + 18.4, y - 5.8],
        [x + 18.4, y - 0.8],
        [x + 13.6, y + 2.2],
        [x + 5.6, y + 2.2],
    ];
    spot.line(c, stroke, bow);
    for side in [-1.0, 1.0] {
        let [far, near] = [35.0, 28.6].map(|out| x + side * out);
        let bracket = [
            [near, y - 15.6],
            [far, y - 15.6],
            [far, y + 15.6],
            [near, y + 15.6],
        ];
        spot.line(c, (3.6, PALE), bracket);
    }
}

/// A navigator in the panel with its course.
pub(super) fn navigator(c: &mut Canvas<'_>, spot: Spot) {
    spot.plate(c, DARK, [-34.0, -21.0, 34.0, 21.0]);
    spot.plate(c, Theme::BLACK, [-29.0, -16.6, 21.0, 16.6]);
    let way = [[-24.0, 11.0], [-6.0, -5.0], [16.0, -11.0]];
    spot.line(c, (2.6, Theme::MAGENTA), way);
    for [x, y] in way {
        spot.disc(c, Theme::WHITE, [x, y, 2.6]);
    }
    for y in [-12.0, 10.0] {
        spot.disc(c, STEEL, [27.4, y, 4.4]);
    }
}

/// A pad with a list of waypoints.
pub(super) fn plans(c: &mut Canvas<'_>, spot: Spot) {
    let back = [[17.0, -16.0], [21.6, 23.4], [13.0, 22.6]];
    spot.fill(c, Rgba8::rgb(60, 164, 208), back);
    let under = [[-20.0, 18.6], [-18.0, 22.0], [10.4, 25.0], [14.0, 18.0]];
    spot.fill(c, STEEL, under);
    let sheet = [[-12.4, -20.4], [18.4, -17.0], [11.4, 22.6], [-22.0, 16.0]];
    spot.fill(c, Theme::WHITE, sheet);
    for ring in 0..7_u8 {
        let along = f32::from(ring) * 4.6;
        spot.disc(c, DARK, [-11.0 + along, -20.2 + along * 0.11, 1.8]);
    }
    let rows = [
        ([-9.6, -9.4], [10.4, -7.4], Theme::MAGENTA),
        ([-12.0, 0.4], [8.0, 2.4], NUMBER),
        ([-14.4, 10.2], [5.4, 12.2], Theme::MAGENTA),
    ];
    for ([x, y], [mark, at], colour) in rows {
        spot.line(c, (3.6, DARK), [[x, y], [x + 14.0, y + 1.4]]);
        spot.disc(c, colour, [mark, at, 4.0]);
    }
}

/// A flight from the side: its climb, its cruise and its descent.
pub(super) fn profile(c: &mut Canvas<'_>, spot: Spot) {
    const CLIMB: Rgba8 = Rgba8::rgb(56, 116, 190);
    const DESCENT: Rgba8 = Rgba8::rgb(196, 200, 226);
    for [x, top] in [
        [-29.0, 13.0],
        [-12.4, -16.0],
        [11.4, -13.0],
        [20.0, 7.0],
        [30.0, 14.0],
    ] {
        spot.line(c, (0.9, DARK), [[x, top], [x, 18.6]]);
    }
    spot.line(c, (2.0, STEEL), [[-38.6, 18.8], [37.6, 18.8]]);
    let climb = [[-39.0, 14.4], [-29.0, 12.0], [-13.0, -13.0]];
    spot.line(c, (2.6, CLIMB), climb);
    let descent = [[11.4, -13.6], [20.0, 6.4], [30.0, 13.4], [37.4, 13.4]];
    spot.line(c, (2.6, DESCENT), [descent[0], descent[1]]);
    spot.line(c, (2.6, DESCENT), [descent[1], descent[2], descent[3]]);
    let aircraft = [
        [-13.4, -19.0],
        [-11.0, -19.0],
        [-9.4, -16.4],
        [8.0, -17.4],
        [13.0, -14.6],
        [10.0, -12.4],
        [-12.4, -13.6],
    ];
    spot.fill(c, Theme::WHITE, aircraft);
}

/// A stopwatch.
pub(super) fn watch(c: &mut Canvas<'_>, spot: Spot) {
    spot.arc(c, (2.8, GOLD), [-15.6, -16.6, 7.6], [0.0, 359.0]);
    spot.line(c, (3.4, GOLD), [[-10.0, -11.0], [-5.0, -7.0]]);
    spot.line(c, (5.0, GOLD), [[8.0, -13.0], [9.6, -20.0]]);
    spot.line(c, (6.0, Theme::MAGENTA), [[9.4, -20.6], [10.2, -24.0]]);
    spot.disc(c, GOLD, [2.4, 5.4, 20.4]);
    spot.disc(c, Rgba8::rgb(160, 214, 238), [2.4, 5.4, 17.0]);
    spot.disc(c, Theme::WHITE, [2.4, 5.4, 13.4]);
    let hand = [[-3.0, -2.6], [2.4, 6.0], [2.4, 14.0]];
    spot.line(c, (2.6, Rgba8::rgb(170, 60, 160)), hand);
    spot.line(c, (2.0, Rgba8::rgb(150, 90, 40)), [[2.4, 6.0], [7.6, -1.6]]);
}

/// A flag on a hill.
pub(super) fn flag(c: &mut Canvas<'_>, spot: Spot) {
    let earth = [0.0, 0.0, 32.4];
    spot.disc(c, Rgba8::rgb(16, 200, 232), earth);
    spot.cut(c, Rgba8::rgb(112, 98, 92), earth, [91.0, 275.0]);
    spot.cut(c, Rgba8::rgb(110, 210, 24), earth, [84.0, 262.0]);
    let slope = [[14.0, 6.6], [28.6, 14.6], [20.0, 25.0], [-2.0, 20.6]];
    spot.fill(c, Rgba8::rgb(44, 140, 16), slope);
    spot.cut(c, Rgba8::rgb(170, 236, 40), earth, [160.0, 246.0]);
    let pole = [[-23.0, -15.6], [-12.4, 21.0]];
    spot.line(c, (4.0, DARK), pole);
    spot.line(c, (2.4, STEEL), pole);
    let cloth = [
        [-20.6, -17.6],
        [-9.0, -19.4],
        [8.0, -14.6],
        [27.6, -10.4],
        [14.0, -4.0],
        [-4.0, -6.4],
        [-16.4, -2.0],
    ];
    spot.fill(c, Rgba8::rgb(246, 136, 12), cloth);
    let fold = [[0.0, -17.0], [8.0, -14.6], [10.6, -5.0], [0.6, -6.0]];
    spot.fill(c, Rgba8::rgb(180, 40, 8), fold);
}

/// A list with its ticks.
pub(super) fn checks(c: &mut Canvas<'_>, spot: Spot) {
    spot.plate(c, PALE, [-18.0, -24.0, 18.0, 24.0]);
    for y in [-13.0, 0.0, 13.0] {
        spot.line(c, (3.0, DARK), [[-1.0, y], [14.0, y]]);
        let tick = [[-14.0, y], [-10.6, y + 4.0], [-5.0, y - 5.0]];
        spot.line(c, (3.0, Rgba8::rgb(0, 150, 24)), tick);
    }
}

/// A mast that sends to every side.
pub(super) fn tower(c: &mut Canvas<'_>, spot: Spot) {
    const MAST: Rgba8 = Rgba8::rgb(128, 146, 148);
    for ray in 0..8_u8 {
        if ray == 4 {
            continue;
        }
        let (sin, cos) = (f32::from(ray) * FRAC_PI_4).sin_cos();
        let [near, far] = [7.0, 20.4].map(|out| [sin * out, -15.6 - cos * out]);
        spot.line(c, (2.0, RAY), [near, far]);
    }
    // Its half width at a height.
    let half = |y: f32| 3.4 + (y + 8.0) * 0.44;
    for side in [-1.0, 1.0] {
        let leg = [[side * half(-8.0), -8.0], [side * half(30.0), 30.0]];
        spot.line(c, (2.0, MAST), leg);
    }
    spot.line(c, (1.2, MAST), [[0.0, -8.0], [0.0, 34.0]]);
    for [upper, lower] in [[-8.0, 3.0], [3.0, 15.0], [15.0, 29.0]] {
        for side in [-1.0, 1.0] {
            let brace = [[-side * half(upper), upper], [side * half(lower), lower]];
            spot.line(c, (1.2, MAST), brace);
        }
    }
    spot.line(c, (3.4, STEEL), [[-4.6, -8.6], [4.6, -8.6]]);
    spot.disc(c, PALE, [0.0, -14.6, 2.4]);
}

/// The sign of a danger.
pub(super) fn warning(c: &mut Canvas<'_>, spot: Spot) {
    spot.fill(c, Theme::WHITE, [[0.0, -29.0], [32.0, 26.0], [-32.0, 26.0]]);
    let red = Rgba8::rgb(214, 16, 24);
    spot.fill(c, red, [[0.0, -23.0], [26.6, 23.0], [-26.6, 23.0]]);
    let stroke = [[-3.6, -9.0], [3.6, -9.0], [2.2, 9.0], [-2.2, 9.0]];
    spot.fill(c, Theme::WHITE, stroke);
    spot.disc(c, Theme::WHITE, [0.0, 15.6, 3.4]);
}

pub(super) fn toolbox(c: &mut Canvas<'_>, spot: Spot) {
    const LID: Rgba8 = Rgba8::rgb(206, 184, 130);
    const SIDE: Rgba8 = Rgba8::rgb(146, 128, 84);
    const FRONT: Rgba8 = Rgba8::rgb(188, 164, 108);
    let handle = [[-9.6, -13.0], [-8.0, -21.0], [6.8, -23.4], [9.4, -15.6]];
    spot.line(c, (4.0, DARK), handle);
    spot.line(c, (2.6, STEEL), handle);
    let lid = [
        [-32.0, -1.0],
        [-22.0, -13.4],
        [20.6, -17.4],
        [31.0, -5.4],
        [-6.4, 4.6],
    ];
    spot.fill(c, LID, lid);
    let end = [[-32.0, -1.0], [-6.4, 4.6], [-3.4, 23.4], [-31.4, 14.4]];
    spot.fill(c, SIDE, end);
    let front = [[-6.4, 4.6], [31.0, -5.4], [30.4, 12.0], [-3.4, 23.4]];
    spot.fill(c, FRONT, front);
    spot.line(c, (1.0, DARK), [[-32.0, -1.0], [-6.4, 4.6], [31.0, -5.4]]);
    spot.plate(c, STEEL, [12.8, -4.0, 18.0, 6.4]);
    spot.disc(c, DARK, [15.4, 2.4, 1.6]);
}

/// Callipers and a wheel with teeth.
pub(super) fn callipers(c: &mut Canvas<'_>, spot: Spot) {
    let handle = [[-33.0, 25.6], [-8.6, -7.0]];
    spot.line(c, (7.4, Rgba8::rgb(150, 88, 24)), handle);
    spot.line(c, (5.0, GOLD), handle);
    for jaw in [
        [[-4.0, -27.0], [6.0, -23.0], [16.0, -11.0]],
        [[-10.0, -11.0], [0.0, -7.6], [9.4, -2.4]],
    ] {
        spot.line(c, (5.0, STEEL), jaw);
        spot.line(c, (2.4, PALE), jaw);
    }
    spot.disc(c, Rgba8::rgb(120, 176, 204), [-3.4, -19.6, 7.4]);
    spot.disc(c, Theme::WHITE, [-3.4, -19.6, 5.4]);
    spot.disc(c, Theme::RED, [-3.4, -19.6, 1.6]);
    let green = Rgba8::rgb(0, 196, 32);
    for tooth in 0..8_u8 {
        let (sin, cos) = (f32::from(tooth) * FRAC_PI_4).sin_cos();
        let [near, far] = [9.0, 15.4].map(|out| [19.4 + sin * out, 13.4 - cos * out]);
        spot.line(c, (4.6, green), [near, far]);
    }
    spot.arc(c, (4.6, green), [19.4, 13.4, 9.6], [0.0, 359.0]);
}

/// A sheet with three rows, as large as it stands before the title.
pub(super) fn list(c: &mut Canvas<'_>, spot: Spot) {
    spot.plate(c, Rgba8::rgb(120, 158, 176), [-20.4, -15.4, 20.4, 15.4]);
    spot.plate(c, Rgba8::rgb(206, 226, 234), [-20.4, -15.4, 20.4, 2.0]);
    spot.plate(c, Rgba8::rgb(170, 200, 212), [-20.4, 2.0, 20.4, 15.4]);
    for y in [-9.8, 0.0, 9.8] {
        spot.plate(c, Rgba8::rgb(60, 96, 124), [-17.4, y - 2.4, -12.4, y + 2.4]);
        spot.line(c, (2.2, Rgba8::rgb(24, 40, 52)), [[-10.4, y], [17.6, y]]);
    }
}

/// A letter.
pub(super) fn envelope(c: &mut Canvas<'_>, spot: Spot) {
    spot.plate(c, PALE, [-28.0, -18.0, 28.0, 18.0]);
    for side in [-1.0, 1.0] {
        spot.line(c, (1.6, DARK), [[side * 28.0, 18.0], [side * 7.0, 1.0]]);
    }
    spot.line(c, (2.0, DARK), [[-28.0, -18.0], [0.0, 6.0], [28.0, -18.0]]);
}

/// The lamps of the crew alerts.
pub(super) fn lamps(c: &mut Canvas<'_>, spot: Spot) {
    let rows = [Theme::RED, Theme::YELLOW, Theme::WHITE];
    for (row, colour) in rows.into_iter().enumerate() {
        let y = -21.0 + row as f32 * 15.0;
        spot.plate(c, colour, [-26.0, y, 26.0, y + 11.0]);
        spot.line(c, (2.4, Theme::BLACK), [[-19.0, y + 5.5], [19.0, y + 5.5]]);
    }
}

/// A cloth on a screen.
pub(super) fn cloth(c: &mut Canvas<'_>, spot: Spot) {
    spot.plate(c, DARK, [-33.0, -22.0, 33.0, 22.0]);
    spot.plate(c, Theme::BLACK, [-29.0, -18.0, 29.0, 18.0]);
    let wiped = [[-29.0, 18.0], [-29.0, 2.0], [2.0, -18.0], [16.0, -18.0]];
    spot.fill(c, Rgba8::rgb(60, 66, 74), wiped);
    let cloth = [[2.0, -10.0], [24.0, -6.0], [28.0, 15.0], [6.0, 12.0]];
    spot.fill(c, Rgba8::rgb(240, 214, 96), cloth);
    spot.line(c, (1.4, GOLD), [[8.0, -4.0], [20.0, 8.0]]);
}
