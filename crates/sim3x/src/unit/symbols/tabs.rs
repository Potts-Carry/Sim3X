//! The signs on the tabs of the waypoint page.

use sim_glass::{Canvas, PageCaps, Point, Rgba8, Theme};

use super::super::act::Page;
use super::super::act::waypoint_tab::{
    CHARTS, DIRECTORY, FREQUENCIES, INFO, NOTICES, RUNWAYS, WEATHER,
};
use super::super::style::bold;
use super::page;
use super::spot::Spot;

/// Half the size the places below are given at, pixels.
const DRAWN: f32 = 18.0;

const WAVES: Rgba8 = Rgba8::rgb(0, 134, 170);
const MAST: Rgba8 = Rgba8::rgb(188, 203, 210);
const PAVED: Rgba8 = Rgba8::rgb(146, 151, 157);
const CASE: Rgba8 = Rgba8::rgb(226, 229, 231);
const SHADOW: Rgba8 = Rgba8::rgb(164, 168, 172);
const SCREEN: Rgba8 = Rgba8::rgb(0, 96, 128);
const PAD: Rgba8 = Rgba8::rgb(214, 170, 130);
const COVER: Rgba8 = Rgba8::rgb(194, 208, 224);
const SPINE: Rgba8 = Rgba8::rgb(52, 112, 158);
const LEAVES: Rgba8 = Rgba8::rgb(236, 230, 214);
const BINDER: Rgba8 = Rgba8::rgb(0, 140, 62);
const ROLL: Rgba8 = Rgba8::rgb(204, 232, 204);

/// The sign of the tab `index`, `half` its size.
pub(crate) fn tab(c: &mut Canvas<'_>, at: Point, half: f32, index: usize) {
    let scale = half / DRAWN;
    let spot = Spot { at, scale };
    match index {
        INFO => info(c, spot),
        FREQUENCIES => station(c, spot),
        RUNWAYS => runways(c, spot),
        WEATHER => page(c, at, half * 1.1, Page::Weather),
        NOTICES => briefing(c, spot),
        DIRECTORY => book(c, spot),
        CHARTS => charts(c, spot),
        _ => {}
    }
}

/// An airport with the letter of what is told of it.
fn info(c: &mut Canvas<'_>, spot: Spot) {
    let arms = [[[-18.0, 0.0], [18.0, 0.0]], [[0.0, -18.0], [0.0, 18.0]]];
    for arm in arms {
        spot.line(c, (4.8, Theme::MAGENTA), arm);
    }
    spot.disc(c, Theme::MAGENTA, [0.0, 0.0, 13.4]);
    c.text(spot.to(0.0, 0.4), bold(PageCaps::VALUE, Theme::WHITE), "i");
}

/// A mast before the waves it sends.
fn station(c: &mut Canvas<'_>, spot: Spot) {
    for radius in [17.2_f32, 13.8, 10.4, 7.0] {
        for sweep in [[0.95, 2.1], [-2.5, 2.7]] {
            let at = spot.to(0.9, 0.0);
            c.arc(at, radius * spot.scale, sweep, 1.8 * spot.scale, WAVES);
        }
    }
    let mast = [
        [-15.4, 15.0],
        [9.0, -17.0],
        [13.0, -16.5],
        [0.8, 7.6],
        [0.5, 14.5],
        [3.0, 18.0],
        [-18.7, 18.0],
    ];
    spot.fill(c, MAST, mast);
    spot.line(c, (1.2, Theme::WHITE), [[-18.7, 17.6], [3.0, 17.6]]);
}

/// Two runways that cross.
fn runways(c: &mut Canvas<'_>, spot: Spot) {
    let ways = [
        [[-14.1, 15.7], [17.7, -15.7]],
        [[-22.9, -5.3], [23.4, -5.3]],
    ];
    for [[left, low], [right, high]] in ways {
        let along = |share: f32| [left + (right - left) * share, low + (high - low) * share];
        spot.line(c, (7.2, CASE), [0.0, 1.0].map(along));
        spot.line(c, (5.6, PAVED), [0.02, 0.98].map(along));
        for dash in 0..9_u8 {
            let start = 0.1 + f32::from(dash) * 0.09;
            let dash = [along(start), along(start + 0.05)];
            spot.line(c, (1.0, Theme::WHITE), dash);
        }
    }
}

/// A headset beside a screen with weather on it.
fn briefing(c: &mut Canvas<'_>, spot: Spot) {
    let band = spot.to(-16.6, -3.5);
    c.arc(band, 7.4 * spot.scale, [-1.6, 3.2], 1.8 * spot.scale, CASE);
    for x in [-23.4, -11.4] {
        spot.line(c, (2.8, PAD), [[x, -5.4], [x, 5.0]]);
    }
    spot.line(c, (1.0, SHADOW), [[-24.0, 5.0], [-21.5, 8.0], [-17.5, 9.0]]);
    spot.disc(c, SHADOW, [-17.0, 9.0, 1.8]);

    let top = [
        [-4.7, -16.7],
        [4.6, -16.7],
        [15.2, -16.4],
        [25.0, -13.2],
        [17.7, -10.5],
    ];
    spot.fill(c, Theme::WHITE, top);
    let side = [[17.7, -10.5], [25.0, -13.2], [25.0, 2.0], [16.5, 9.5]];
    spot.fill(c, SHADOW, side);
    let face = [[-4.7, -16.7], [17.7, -10.5], [16.5, 9.5], [-4.7, -0.5]];
    spot.fill(c, CASE, face);
    let screen = [[-3.3, -14.5], [13.0, -9.9], [12.7, 5.5], [-3.5, -1.5]];
    spot.fill(c, SCREEN, screen);
    for [x, y, size] in [[0.4, -7.2, 3.2], [7.5, -6.1, 2.4], [9.0, 0.5, 2.4]] {
        spot.disc(c, Theme::GREEN, [x, y, size]);
        spot.disc(c, Theme::YELLOW, [x, y, size * 0.75]);
        spot.disc(c, Theme::RED, [x, y, size * 0.45]);
    }
    let keys = [[-1.0, 1.4], [15.2, 10.0], [7.0, 17.0], [-7.8, 7.0]];
    spot.fill(c, CASE, keys);
    for down in [0.25_f32, 0.5, 0.75] {
        let from = [-1.0 - 6.8 * down + 1.0, 1.4 + 5.6 * down + 0.5];
        let to = [15.2 - 8.2 * down - 1.4, 10.0 + 7.0 * down - 0.7];
        spot.line(c, (1.1, Theme::BLACK), [from, to]);
    }
}

/// A closed book.
fn book(c: &mut Canvas<'_>, spot: Spot) {
    let leaves = [[21.5, -1.1], [21.5, 5.0], [3.4, 17.0], [7.7, 7.6]];
    spot.fill(c, LEAVES, leaves);
    let cover = [[-4.1, -18.0], [21.5, -1.1], [7.7, 7.6], [-14.7, -7.4]];
    spot.fill(c, COVER, cover);
    let spine = [
        [-14.7, -7.4],
        [7.7, 7.6],
        [3.4, 17.0],
        [-21.6, 2.6],
        [-21.6, -3.0],
    ];
    spot.fill(c, SPINE, spine);
    spot.line(c, (0.8, Theme::BLACK), [[-21.6, -3.0], [5.6, 12.6]]);
    let square = |[x, y]: [f32; 2]| {
        let half = 4.6;
        [
            [x - half, y - half],
            [x + half, y - half],
            [x + half, y + half],
            [x - half, y + half],
        ]
    };
    spot.fill(c, Theme::MAGENTA, square([-2.6, -8.9]));
    spot.line(c, (1.8, Theme::WHITE), [[-2.6, -11.4], [-2.6, -6.4]]);
    spot.fill(c, Theme::CYAN, square([8.0, -1.4]));
    spot.line(c, (1.4, Theme::WHITE), [[5.6, 0.8], [10.4, -3.6]]);
}

/// A bound pile of charts, the cover turned back.
fn charts(c: &mut Canvas<'_>, spot: Spot) {
    let cover = [
        [-24.0, -5.5],
        [-21.0, -4.9],
        [-18.5, 0.7],
        [-4.7, 13.2],
        [-12.2, 16.7],
        [-16.0, 7.0],
        [-24.0, 0.7],
    ];
    spot.fill(c, BINDER, cover);
    let pile = [
        [-19.1, -0.7],
        [6.5, 8.9],
        [24.0, -2.0],
        [24.0, 5.1],
        [5.2, 16.7],
        [-19.1, 2.6],
    ];
    spot.fill(c, SHADOW, pile);
    let page = [
        [-19.1, -0.7],
        [-0.4, -10.9],
        [14.0, -8.0],
        [24.0, -3.0],
        [6.5, 8.9],
    ];
    spot.fill(c, Theme::WHITE, page);
    let roll = [[-22.9, -6.1], [-3.5, -15.5], [-0.4, -11.7], [-19.7, -1.7]];
    spot.fill(c, ROLL, roll);
    spot.line(
        c,
        (1.0, Theme::BLACK),
        [[-19.1, 0.6], [6.4, 10.4], [24.0, -1.0]],
    );
    spot.line(c, (1.0, Theme::BLACK), [[-2.2, -5.5], [9.6, -1.1]]);
    spot.line(
        c,
        (1.0, Theme::BLACK),
        [
            [1.4, 2.6],
            [11.0, 1.0],
            [19.0, -1.6],
            [18.0, -4.4],
            [11.0, -2.4],
        ],
    );
    c.ring(spot.to(-2.2, -5.5), 2.2 * spot.scale, 1.0, Theme::BLACK);
}
