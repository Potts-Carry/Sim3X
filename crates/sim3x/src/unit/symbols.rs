//! Map symbols.

mod answers;
mod chart;
mod menu;
mod pages;
mod setup;
mod spot;
mod tabs;
mod tools;

use sim_glass::{Canvas, Point, Rgba8, Theme, polar, pt};

pub(crate) use answers::answer;
pub(crate) use chart::{Ground, airport, known, navaid, place};
pub(crate) use pages::page;
pub(crate) use spot::Spot;
pub(crate) use tabs::tab;
pub(crate) use tools::{Sign, picture, sign};

fn triangle(at: Point, half: f32) -> [Point; 3] {
    [0.0_f32, 120.0, 240.0].map(|deg| polar(at, half, deg.to_radians()))
}

fn square(at: Point, half: f32) -> [Point; 4] {
    [
        pt(at.x - half, at.y - half),
        pt(at.x + half, at.y - half),
        pt(at.x + half, at.y + half),
        pt(at.x - half, at.y + half),
    ]
}

/// The aircraft, its nose toward `clockwise_rad`.
pub(crate) fn ownship(c: &mut Canvas<'_>, at: Point, clockwise_rad: f32, size: f32) {
    aircraft(c, (at, size), clockwise_rad, Theme::WHITE);
}

/// Half the outline of the aircraft from its nose to its tail, in parts of half its span.
const AIRCRAFT: [(f32, f32); 12] = [
    (0.0, -0.84),
    (0.07, -0.8),
    (0.1, -0.68),
    (0.11, -0.19),
    (1.0, -0.02),
    (1.0, 0.17),
    (0.2, 0.17),
    (0.2, 0.37),
    (0.05, 0.54),
    (0.05, 0.62),
    (0.4, 0.74),
    (0.4, 0.86),
];
/// From this size on the lines on its body are told apart, pixels.
const LINED_PX: f32 = 18.0;

/// The aircraft in a colour of its own.
pub(crate) fn aircraft(
    c: &mut Canvas<'_>,
    (at, size): (Point, f32),
    clockwise_rad: f32,
    colour: Rgba8,
) {
    let side = |mirror: f32| AIRCRAFT.map(|(x, y)| pt(mirror * x * size, y * size));
    let mut outline = side(1.0).to_vec();
    outline.push(pt(0.0, 0.78 * size));
    outline.extend(side(-1.0).into_iter().rev().take(AIRCRAFT.len() - 1));
    c.placed(at, clockwise_rad, |c| {
        c.edged_polygon(&outline, colour, 1.5, Theme::BLACK);
        if size < LINED_PX {
            return;
        }
        let faint = Theme::with_alpha(Theme::BLACK, 90);
        for side in [-0.1, 0.1] {
            let [from, to] = [-0.17, 0.17].map(|y| pt(side * size, y * size));
            c.line(from, to, 0.9, faint);
        }
        let spinner = -0.57 * size;
        let ends = [-0.1, 0.1].map(|x| pt(x * size, spinner));
        c.path(&ends, 1.0, Theme::with_alpha(Theme::BLACK, 190));
    });
}

/// A tower seen from the side: its foot at `foot`, `high` pixels tall and leaning by
/// `leaning_rad` with the horizon, with rays at the top when it is lighted.
pub(crate) fn tower(
    c: &mut Canvas<'_>,
    foot: Point,
    high: f32,
    leaning_rad: f32,
    colour: Rgba8,
    lighted: bool,
) {
    let half = (high * 0.28).clamp(3.0, 14.0);
    c.placed(foot, -leaning_rad, |c| {
        let shape = [pt(-half, 0.0), pt(0.0, -high), pt(half, 0.0)];
        c.path(&shape, 4.0, Theme::BLACK);
        c.path(&shape, 2.0, colour);
        c.disc(pt(0.0, -1.0), 2.0, colour);
        if !lighted {
            return;
        }
        for side in [-1.0_f32, 1.0] {
            for (x, y) in [(5.0, -3.0), (5.5, 1.0)] {
                let from = pt(side * 2.0, -high + y * 0.4);
                c.line(from, pt(side * x, -high + y), 1.5, colour);
            }
        }
        c.line(pt(0.0, -high - 2.0), pt(0.0, -high - 6.0), 1.5, colour);
    });
}
