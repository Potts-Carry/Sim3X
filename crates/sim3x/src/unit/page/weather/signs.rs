//! The signs on the tabs of the weather page.

use sim_glass::{Canvas, Point, Rgba8, Theme, polar};

use super::super::super::symbols::Spot;
use super::super::chart_frame::dotted;
use super::product::Product;

const CLOUD: Rgba8 = Rgba8::rgb(244, 248, 250);
const CLOUD_BEHIND: Rgba8 = Rgba8::rgb(206, 218, 226);
const NET: Rgba8 = Rgba8::rgb(44, 96, 44);
const SCALE: Rgba8 = Rgba8::rgb(20, 96, 28);
const SCALE_FIGURES: Rgba8 = Rgba8::rgb(0, 128, 0);
const BULB: Rgba8 = Rgba8::rgb(96, 172, 220);
const WIND: Rgba8 = Rgba8::rgb(0, 200, 56);
const ORANGE: Rgba8 = Rgba8::rgb(226, 122, 42);
const HATCHED: Rgba8 = Rgba8::rgb(208, 28, 28);
const CLOSED: Rgba8 = Rgba8::rgb(82, 146, 186);
const FLAKE: Rgba8 = Rgba8::rgb(112, 178, 200);
const FLAKE_BRANCH: Rgba8 = Rgba8::rgb(28, 88, 112);
const PAPER: Rgba8 = Rgba8::rgb(232, 235, 235);
const PRINT: Rgba8 = Rgba8::rgb(166, 174, 176);
const BAND: Rgba8 = Rgba8::rgb(206, 208, 210);
const CUP: Rgba8 = Rgba8::rgb(186, 152, 122);
const ROUGH: Rgba8 = Rgba8::rgb(52, 176, 186);

/// Draws the sign of `product` round `at`.
pub(super) fn draw(c: &mut Canvas<'_>, product: Product, at: Point) {
    let spot = Spot { at, scale: 1.0 };
    match product {
        Product::Radar => radar(c, spot),
        Product::CloudTops => {
            let behind = [
                [-18.5, 2.5, 5.0],
                [-10.0, -4.0, 7.0],
                [0.0, -6.5, 7.5],
                [8.5, -2.5, 6.0],
            ];
            cloud(c, spot, CLOUD_BEHIND, behind);
            cloud(c, spot, CLOUD, FRONT);
        }
        Product::Winds => winds(c, spot),
        Product::Temperatures => temperatures(c, spot),
        Product::Lightning => spot.fill(
            c,
            Theme::YELLOW,
            [
                [0.0, -24.0],
                [-13.0, 3.0],
                [-1.0, 3.0],
                [1.0, 25.0],
                [14.0, -4.0],
                [2.0, -4.0],
            ],
        ),
        Product::Metars => flags(c, spot),
        Product::Airmets => airmets(c, spot),
        Product::CentreAdvisories => {
            let corners = [[-25.0, -8.5], [25.0, -15.5], [19.0, 14.5], [-21.5, 12.5]];
            area(c, spot, ORANGE, corners);
        }
        Product::Sigmets => {
            let corners = [[-26.0, -13.5], [25.0, -16.5], [19.0, 16.0], [-21.5, 12.5]];
            area(c, spot, Theme::YELLOW, corners);
        }
        Product::Restrictions => restrictions(c, spot),
        Product::PilotReports => pilot_reports(c, spot),
        Product::Turbulence => {
            spot.line(c, (2.4, ROUGH), [[-9.8, 8.0], [0.0, -12.0], [9.8, 8.0]]);
            for [from, to] in [[-21.5, -12.5], [-5.0, 6.0], [12.5, 20.5]] {
                spot.line(c, (2.0, ROUGH), [[from, 8.0], [to, 8.0]]);
            }
        }
        Product::Icing => icing(c, spot),
    }
}

/// The nearer one of the two clouds.
const FRONT: [[f32; 3]; 4] = [
    [4.0, 7.0, 5.0],
    [11.0, 3.0, 6.0],
    [19.0, 7.0, 5.0],
    [11.0, 8.0, 5.0],
];

fn cloud<const N: usize>(c: &mut Canvas<'_>, spot: Spot, colour: Rgba8, parts: [[f32; 3]; N]) {
    for part in parts {
        spot.disc(c, colour, part);
    }
}

/// A closed line of dots.
fn area(c: &mut Canvas<'_>, spot: Spot, colour: Rgba8, corners: [[f32; 2]; 4]) {
    let [first, second, third, last] = corners.map(|[x, y]| spot.to(x, y));
    dotted(c, &[first, second, third, last, first], 2.0, colour);
}

/// A station's ball over the ground it looks at.
fn radar(c: &mut Canvas<'_>, spot: Spot) {
    let net = [[-24.0, -1.0], [0.0, -14.0], [22.0, -2.0], [2.0, 15.0]];
    let [left, back, right, front] = net;
    spot.line(c, (1.0, NET), [left, back, right, front, left]);
    spot.line(c, (1.0, NET), [[-12.0, -7.5], [12.0, 6.5]]);
    spot.line(c, (1.0, NET), [[11.0, -8.0], [-11.0, 7.0]]);
    let rain = [
        ([-12.5, 0.0], [8.5, 5.0], Rgba8::rgb(20, 132, 28)),
        ([-12.0, 0.0], [6.0, 3.6], Rgba8::rgb(236, 200, 40)),
        ([-12.0, 0.2], [3.4, 2.0], Rgba8::rgb(226, 106, 28)),
        ([13.0, -4.0], [5.0, 3.6], Rgba8::rgb(20, 132, 28)),
        ([13.0, -4.0], [3.2, 2.0], Rgba8::rgb(236, 200, 40)),
    ];
    for ([x, y], [wide, high], colour) in rain {
        let corners = [
            [x - wide, y + high * 0.2],
            [x - wide * 0.4, y - high],
            [x + wide * 0.6, y - high * 0.7],
            [x + wide, y + high * 0.4],
            [x + wide * 0.2, y + high],
        ];
        spot.fill(c, colour, corners);
    }
    spot.line(
        c,
        (2.0, Rgba8::rgb(96, 100, 112)),
        [[1.5, -5.0], [2.0, 10.0]],
    );
    spot.disc(c, Rgba8::rgb(196, 200, 204), [1.8, -9.8, 6.4]);
    spot.disc(c, Theme::WHITE, [1.0, -11.0, 5.0]);
}

/// The mark of a wind from the east: a ring with a staff and the feathers for its speed.
fn winds(c: &mut Canvas<'_>, spot: Spot) {
    c.ring(spot.to(-17.0, 5.7), 7.6, 2.3, WIND);
    spot.line(c, (2.3, WIND), [[-10.2, 2.4], [20.2, -12.2]]);
    let feathers = [
        [[3.8, -4.3], [10.5, 7.6]],
        [[11.5, -8.0], [18.0, 3.8]],
        [[20.2, -12.2], [26.0, 0.0]],
    ];
    for feather in feathers {
        spot.line(c, (2.3, WIND), feather);
    }
}

/// A thermometer before the altitudes it is read at.
fn temperatures(c: &mut Canvas<'_>, spot: Spot) {
    for y in [-12.4, -4.6, 3.0, 10.7] {
        spot.line(c, (1.4, SCALE), [[-25.0, y], [13.0, y]]);
        for x in [16.0, 20.0, 24.0] {
            spot.line(c, (2.0, SCALE_FIGURES), [[x, y - 2.5], [x, y + 2.5]]);
        }
    }
    spot.line(c, (7.0, CLOUD), [[-5.6, -18.8], [-5.6, -4.0]]);
    spot.line(c, (7.0, BULB), [[-5.6, -4.0], [-5.6, 10.0]]);
    spot.disc(c, BULB, [-5.6, 13.0, 6.0]);
}

/// Flags in the colours of the four kinds of weather an airport reports.
fn flags(c: &mut Canvas<'_>, spot: Spot) {
    let colours = [
        Theme::RED,
        Theme::CYAN,
        Rgba8::rgb(0, 200, 40),
        Theme::YELLOW,
    ];
    for (place, colour) in colours.into_iter().enumerate() {
        let (x, y) = (-26.0 + place as f32 * 11.7, -13.0 + place as f32 * 3.2);
        spot.fill(
            c,
            colour,
            [[x, y], [x + 11.7, y + 1.8], [x + 5.6, y + 17.0]],
        );
    }
    spot.line(c, (2.0, Theme::YELLOW), [[18.0, -1.8], [26.0, -2.6]]);
}

/// Several areas over each other.
fn airmets(c: &mut Canvas<'_>, spot: Spot) {
    let places =
        |line: &[[f32; 2]]| -> Vec<Point> { line.iter().map(|[x, y]| spot.to(*x, *y)).collect() };
    let orange = places(&[[-25.0, -15.0], [4.0, -5.0], [5.0, 4.5], [-25.0, 14.0]]);
    dotted(c, &orange, 2.0, ORANGE);
    let cyan = [
        [-21.0, -3.0],
        [20.0, -14.5],
        [21.0, -1.0],
        [15.0, 6.0],
        [-15.0, 14.0],
        [-21.0, -3.0],
    ];
    dotted(c, &places(&cyan), 2.0, Rgba8::rgb(40, 184, 206));
    let magenta = places(&[[2.0, -14.5], [11.5, 4.5], [26.0, 9.0]]);
    dotted(c, &magenta, 2.0, Rgba8::rgb(206, 40, 206));
}

/// Closed space.
fn restrictions(c: &mut Canvas<'_>, spot: Spot) {
    const RADIUS: f32 = 24.5;
    let turned = |along: f32, off: f32| {
        // The lines rise to the right.
        let (sin, cos) = (-48.0_f32).to_radians().sin_cos();
        [along * cos - off * sin, along * sin + off * cos]
    };
    for line in -3..=3_i8 {
        let off = f32::from(line) * 6.4;
        let half = (RADIUS * RADIUS - off * off).max(0.0).sqrt();
        spot.line(c, (2.2, HATCHED), [turned(-half, off), turned(half, off)]);
    }
    c.ring(spot.at, RADIUS, 2.6, HATCHED);
    let corner = |turn: u8| {
        let at = polar(spot.at, 13.5, (f32::from(turn) * 45.0 + 22.5).to_radians());
        [at.x - spot.at.x, at.y - spot.at.y]
    };
    let ring = [0, 1, 2, 3, 4, 5, 6, 7, 0].map(corner);
    spot.line(c, (2.0, CLOSED), ring);
}

/// The form a report is written down on, and the set it is given over.
fn pilot_reports(c: &mut Canvas<'_>, spot: Spot) {
    let [top_left, top_right, low_right, low_left] =
        [[-25.0, -13.5], [-1.0, -18.0], [5.5, 13.0], [-16.5, 17.5]];
    spot.fill(c, PAPER, [top_left, top_right, low_right, low_left]);
    let between = |[ax, ay]: [f32; 2], [bx, by]: [f32; 2], share: f32| {
        [ax + (bx - ax) * share, ay + (by - ay) * share]
    };
    for share in [0.2, 0.4, 0.6, 0.8] {
        let across = [
            between(top_left, low_left, share),
            between(top_right, low_right, share),
        ];
        spot.line(c, (1.0, PRINT), across);
        let down = [
            between(top_left, top_right, share),
            between(low_left, low_right, share),
        ];
        spot.line(c, (1.0, PRINT), down);
    }
    let arc = |turn: i8| {
        let at = polar(
            spot.to(13.5, 1.0),
            10.0,
            (f32::from(turn) * 18.0).to_radians(),
        );
        [at.x - spot.at.x, at.y - spot.at.y]
    };
    spot.line(
        c,
        (2.2, BAND),
        [-5, -4, -3, -2, -1, 0, 1, 2, 3, 4, 5].map(arc),
    );
    for x in [4.5, 22.5] {
        spot.line(c, (5.5, CUP), [[x, -1.5], [x, 9.0]]);
    }
    spot.line(c, (1.5, BAND), [[4.5, 9.0], [7.0, 13.5], [11.5, 14.0]]);
    spot.disc(c, PRINT, [12.0, 14.0, 2.0]);
}

/// Flakes on a cloud.
fn icing(c: &mut Canvas<'_>, spot: Spot) {
    let parts = [
        [-13.0, 5.0, 6.0],
        [-3.0, -1.0, 6.5],
        [6.0, 5.0, 6.5],
        [16.0, 6.0, 6.0],
        [2.0, 6.0, 5.5],
    ];
    cloud(c, spot, CLOUD, parts);
    for [x, y, radius] in [[-14.5, -8.0, 8.0], [10.5, -6.0, 11.0], [-6.0, 8.5, 8.7]] {
        spot.disc(c, FLAKE, [x, y, radius]);
        for turn in 0..4_u8 {
            let turned = (f32::from(turn) * 45.0).to_radians();
            let ends = [-radius, radius].map(|out| polar(spot.to(x, y), out, turned));
            c.path(&ends, 1.3, FLAKE_BRANCH);
        }
    }
}
