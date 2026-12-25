//! The signs before the names of the databases.

use sim_glass::{Canvas, PageCaps, Point, Rect, Rgba8, Theme, pt};

use sim3x_avionics::navdata::Holds;

use super::super::super::style::bold;

const GREEN: Rgba8 = Rgba8::rgb(72, 176, 84);
const DARK_GREEN: Rgba8 = Rgba8::rgb(30, 112, 48);
const PAPER: Rgba8 = Rgba8::rgb(232, 232, 226);
const LAND: Rgba8 = Rgba8::rgb(196, 188, 132);
const WATER: Rgba8 = Rgba8::rgb(112, 160, 196);
const MAGENTA: Rgba8 = Rgba8::rgb(220, 60, 190);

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

/// The diamond of a waypoint.
fn diamond(c: &mut Canvas<'_>) {
    let corners = [pt(0.0, -10.0), pt(10.0, 0.0), pt(0.0, 10.0), pt(-10.0, 0.0)];
    c.polygon(&corners, MAGENTA);
    c.line(pt(-4.0, 4.0), pt(4.0, -4.0), 2.0, Theme::WHITE);
}

/// A sheet with an approach to a runway.
fn sheet(c: &mut Canvas<'_>) {
    c.fill(Rect::new(-6.0, -10.0, 16.0, 18.0), GREEN);
    c.fill(Rect::new(-10.0, -8.0, 16.0, 18.0), PAPER);
    c.line(pt(-6.0, 6.0), pt(2.0, -4.0), 2.5, Theme::BLACK);
    c.path(
        &[pt(-7.0, -4.0), pt(-3.0, -4.0), pt(2.0, 4.0)],
        1.2,
        Theme::BLACK,
    );
}

/// The sign that shows the way to a taxiway.
fn taxi_sign(c: &mut Canvas<'_>) {
    c.fill(Rect::new(-11.0, -8.0, 22.0, 16.0), Theme::YELLOW);
    c.text(pt(-5.0, 0.0), bold(PageCaps::ROW, Theme::BLACK), "A");
    c.line(pt(0.0, 0.0), pt(6.0, 0.0), 2.0, Theme::BLACK);
    let head = [pt(5.0, -4.0), pt(10.0, 0.0), pt(5.0, 4.0)];
    c.polygon(&head, Theme::BLACK);
}

/// A mast with its light flashing.
fn mast(c: &mut Canvas<'_>) {
    c.path(
        &[pt(-5.0, 10.0), pt(0.0, -2.0), pt(5.0, 10.0)],
        1.8,
        Theme::WHITE,
    );
    for turn in [-1.2_f32, -0.6, 0.0, 0.6, 1.2] {
        let ray = |far: f32| pt(turn.sin() * far, -2.0 - turn.cos() * far);
        c.line(ray(3.0), ray(8.0), 1.4, Theme::WHITE);
    }
}

/// Ground near and nearer.
fn mountains(c: &mut Canvas<'_>) {
    let far = [pt(-2.0, 8.0), pt(4.0, -9.0), pt(10.0, 8.0)];
    let near = [pt(-10.0, 8.0), pt(-4.0, -3.0), pt(3.0, 8.0)];
    c.polygon(&near, Theme::YELLOW);
    c.polygon(&far, Theme::RED);
}

/// An open book.
fn book(c: &mut Canvas<'_>) {
    let left = [pt(0.0, -6.0), pt(-10.0, -9.0), pt(-10.0, 6.0), pt(0.0, 9.0)];
    let right = [pt(0.0, -6.0), pt(10.0, -9.0), pt(10.0, 6.0), pt(0.0, 9.0)];
    c.polygon(&left, GREEN);
    c.polygon(&right, DARK_GREEN);
}

/// A map that was folded twice.
fn folded_map(c: &mut Canvas<'_>) {
    for (left, dips, colour) in [(-11.0, 3.0, LAND), (-3.6, -3.0, WATER), (3.8, 3.0, LAND)] {
        let right = left + 7.4;
        let (up, down) = (dips / 2.0, -dips / 2.0);
        let fold = [
            pt(left, -8.0 + down),
            pt(right, -8.0 + up),
            pt(right, 8.0 + up),
            pt(left, 8.0 + down),
        ];
        c.polygon(&fold, colour);
        c.path(&[fold[0], fold[3]], 0.8, Theme::BLACK);
    }
}
