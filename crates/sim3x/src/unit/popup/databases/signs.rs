//! The signs before the names of the databases, 29 pixels wide.

use sim_glass::{Canvas, PageCaps, Point, Rect, Rgba8, Theme, pt};

use sim3x_avionics::navdata::Holds;

use super::super::super::style::bold;

const GREEN: Rgba8 = Rgba8::rgb(72, 176, 84);
const DARK_GREEN: Rgba8 = Rgba8::rgb(30, 112, 48);
const PAPER: Rgba8 = Rgba8::rgb(232, 232, 226);
const LAND: Rgba8 = Rgba8::rgb(196, 188, 132);
const WATER: Rgba8 = Rgba8::rgb(112, 160, 196);
const MAGENTA: Rgba8 = Rgba8::rgb(220, 60, 190);
const EARTH: Rgba8 = Rgba8::rgb(116, 92, 76);

/// Draws the sign of a database with what it `holds` about `at`.
pub(super) fn draw(c: &mut Canvas<'_>, at: Point, holds: Holds) {
    c.placed(at, 0.0, |c| match holds {
        Holds::Navigation => diamond(c),
        Holds::TerminalCharts => sheet(c),
        Holds::Taxiways => taxi_sign(c),
        Holds::Obstacles => mast(c),
        Holds::Terrain => mountains(c),
        Holds::Directory => book(c),
        Holds::Charts => folded_map(c),
    });
}

/// The diamond of an airport.
fn diamond(c: &mut Canvas<'_>) {
    let side = [
        pt(2.0, -10.5),
        pt(10.5, -2.0),
        pt(14.0, 0.0),
        pt(10.5, 2.0),
        pt(2.0, 10.5),
        pt(0.0, 13.0),
        pt(-2.0, 10.5),
        pt(-10.5, 2.0),
        pt(-14.0, 0.0),
        pt(-10.5, -2.0),
        pt(-2.0, -10.5),
        pt(0.0, -13.0),
    ];
    c.polygon(&side, MAGENTA);
    c.line(pt(-4.5, 5.0), pt(4.5, -5.0), 2.6, Theme::WHITE);
}

/// A sheet with an approach to a runway, before another.
fn sheet(c: &mut Canvas<'_>) {
    c.fill(Rect::new(-9.0, -13.0, 23.0, 20.0), GREEN);
    c.fill(Rect::new(-13.0, -12.0, 21.0, 26.0), PAPER);
    c.line(pt(-4.5, 8.5), pt(4.5, -4.5), 3.4, Theme::BLACK);
    c.path(
        &[pt(-9.0, -6.5), pt(-4.5, -6.5), pt(3.0, 6.0)],
        1.6,
        Theme::BLACK,
    );
}

/// The sign that shows the way to a taxiway.
fn taxi_sign(c: &mut Canvas<'_>) {
    c.fill(Rect::new(-14.5, -12.0, 29.0, 24.0), Theme::YELLOW);
    c.text(pt(-7.0, 0.5), bold(PageCaps::TITLE, Theme::BLACK), "A");
    c.line(pt(0.0, 0.0), pt(8.0, 0.0), 2.8, Theme::BLACK);
    let head = [pt(6.0, -5.5), pt(12.5, 0.0), pt(6.0, 5.5)];
    c.polygon(&head, Theme::BLACK);
}

/// A mast with its light flashing.
fn mast(c: &mut Canvas<'_>) {
    let foot = [pt(-7.5, 13.5), pt(0.0, 1.0), pt(7.5, 13.5)];
    c.path(&foot, 2.6, Theme::WHITE);
    for turn in [-2.0_f32, -1.0, 0.0, 1.0, 2.0] {
        let ray = |far: f32| pt(turn.sin() * far, -3.5 - turn.cos() * far);
        c.line(ray(4.5), ray(10.0), 2.0, Theme::WHITE);
    }
}

/// Ground near and nearer, by its height.
fn mountains(c: &mut Canvas<'_>) {
    for (tip, half, tall) in [(pt(5.5, -13.0), 7.5, 26.5), (pt(-5.0, -5.0), 8.5, 18.5)] {
        // A side at a height above the foot, as a part of the whole.
        let at = |side: f32, part: f32| {
            let down = 1.0 - part;
            pt(tip.x + side * half * down, tip.y + tall * down)
        };
        let peak = [tip, at(1.0, 0.58), at(-1.0, 0.58)];
        let slope = [at(-1.0, 0.58), at(1.0, 0.58), at(1.0, 0.25), at(-1.0, 0.25)];
        let foot = [at(-1.0, 0.25), at(1.0, 0.25), at(1.0, 0.0), at(-1.0, 0.0)];
        c.polygon(&foot, EARTH);
        c.polygon(&slope, Theme::YELLOW);
        c.polygon(&peak, Theme::RED);
    }
}

/// An open book.
fn book(c: &mut Canvas<'_>) {
    c.fill(Rect::new(8.0, -9.5, 3.0, 17.0), PAPER);
    let left = [
        pt(0.0, -4.0),
        pt(-10.0, -12.0),
        pt(-10.0, 7.0),
        pt(0.0, 13.0),
    ];
    let right = [pt(0.0, -4.0), pt(8.0, -12.0), pt(8.0, 7.0), pt(0.0, 13.0)];
    c.polygon(&left, GREEN);
    c.polygon(&right, DARK_GREEN);
}

/// A map that was folded twice.
fn folded_map(c: &mut Canvas<'_>) {
    for (left, dips, colour) in [(-14.5, 4.0, WATER), (-4.8, -4.0, LAND), (4.9, 4.0, WATER)] {
        let right = left + 9.7;
        let (up, down) = (dips / 2.0, -dips / 2.0);
        let fold = [
            pt(left, -10.5 + down),
            pt(right, -10.5 + up),
            pt(right, 10.5 + up),
            pt(left, 10.5 + down),
        ];
        c.polygon(&fold, colour);
        c.path(&[fold[0], fold[3]], 1.0, Theme::BLACK);
    }
}
