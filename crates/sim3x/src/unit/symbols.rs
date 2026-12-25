//! Map symbols.

mod chart;
mod pages;
mod tools;

use sim_glass::{Canvas, PageCaps, Point, Rect, Rgba8, Theme, polar, pt};

use super::style::bold;

use chart::NAVAID;
pub(crate) use chart::{Ground, airport, known, navaid, place};
pub(crate) use pages::{map_setup, page};
pub(crate) use tools::{Sign, sign};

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

/// The aircraft in a colour of its own.
pub(crate) fn aircraft(
    c: &mut Canvas<'_>,
    (at, size): (Point, f32),
    clockwise_rad: f32,
    colour: Rgba8,
) {
    let half = [
        (0.0, -1.0),
        (0.13, -0.72),
        (0.14, -0.25),
        (1.0, 0.16),
        (1.0, 0.34),
        (0.14, 0.18),
        (0.1, 0.62),
        (0.42, 0.84),
        (0.42, 0.98),
        (0.0, 0.88),
    ];
    let mut outline: Vec<Point> = half.iter().map(|(x, y)| pt(x * size, y * size)).collect();
    let mirrored = half.iter().rev().skip(1).take(8);
    outline.extend(mirrored.map(|(x, y)| pt(-x * size, y * size)));
    c.placed(at, clockwise_rad, |c| {
        c.edged_polygon(&outline, colour, 1.5, Theme::BLACK);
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

/// The sign of a tab of the waypoint page.
pub(crate) fn tab(c: &mut Canvas<'_>, at: Point, half: f32, index: usize) {
    use super::act::Page;
    use super::act::waypoint_tab::{DIRECTORY, FREQUENCIES, INFO, NOTICES, RUNWAYS, WEATHER};
    match index {
        INFO => {
            for (across, down) in [(1.0, 0.36), (0.36, 1.0)] {
                let bar = Rect::centred(at, half * 2.0 * across, half * 2.0 * down);
                c.fill(bar, Theme::MAGENTA);
            }
            c.disc(at, half * 0.74, Theme::MAGENTA);
            c.text(at, bold(PageCaps::ROW, Theme::WHITE), "i");
        }
        FREQUENCIES => {
            c.line(
                pt(at.x, at.y - half * 0.3),
                pt(at.x, at.y + half),
                2.5,
                Theme::WHITE,
            );
            for ring in [0.45_f32, 0.85] {
                c.arc(at, half * ring, [0.7, 1.7], 2.0, NAVAID);
                c.arc(at, half * ring, [-2.4, 1.7], 2.0, NAVAID);
            }
        }
        RUNWAYS => {
            for turned in [2.0, 1.05] {
                c.placed(at, turned, |c| {
                    let along = |part: f32| [pt(0.0, -half * part), pt(0.0, half * part)];
                    let [from, to] = along(1.1);
                    c.line(from, to, half * 0.5, Theme::BLACK);
                    c.line(from, to, half * 0.4, Rgba8::rgb(150, 156, 162));
                    let [from, to] = along(0.9);
                    c.line(from, to, 1.2, Theme::WHITE);
                });
            }
        }
        WEATHER => page(c, at, half, Page::Weather),
        NOTICES => {
            let sheet = Rect::new(at.x - half * 0.7, at.y - half, half * 1.4, half * 2.0);
            c.fill(sheet, Theme::WHITE);
            for line in [-0.5, -0.1, 0.3, 0.7] {
                let y = at.y + half * line;
                let [left, right] = [sheet.x + 2.0, sheet.right() - 2.0];
                c.line(pt(left, y), pt(right, y), 1.5, Theme::PANEL);
            }
        }
        DIRECTORY => {
            // An open book.
            for side in [-1.0_f32, 1.0] {
                let leaf = [
                    pt(at.x, at.y - half * 0.6),
                    pt(at.x + side * half, at.y - half * 0.9),
                    pt(at.x + side * half, at.y + half * 0.6),
                    pt(at.x, at.y + half * 0.9),
                ];
                c.edged_polygon(&leaf, Theme::WHITE, 1.0, NAVAID);
                let [inner, outer] = [side * half * 0.2, side * half * 0.8];
                for down in [-0.35_f32, 0.0, 0.35] {
                    let y = at.y + half * down;
                    let line = [pt(at.x + inner, y), pt(at.x + outer, y - half * 0.2)];
                    c.path(&line, 1.4, NAVAID);
                }
            }
        }
        _ => page(c, at, half, Page::Charts),
    }
}
