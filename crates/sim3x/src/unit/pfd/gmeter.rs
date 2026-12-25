//! The accelerometer that takes the compass's place at unusual loads.

use sim_glass::{Canvas, FlightCaps, GroupId, Point, Rect, Theme, Ui, polar, pt};

use sim3x_avionics::Suite;

use super::super::act::Act;
use super::super::style::flight;
use super::hsi::{GROUND, RADIUS, mark};

/// Ends of the scale, g: a little more than the aircraft can take, and as far from the load
/// of level flight on either side.
const SCALE: [f64; 2] = [-2.0, 4.0];
/// Loads the aircraft must stay between, g.
const LIMITS: [f64; 2] = [-1.52, 3.8];
/// Degrees that a g takes. What is left of the circle parts the ends of the scale.
const DEG_PER_G: f64 = 57.0;

/// The direction of `g` on the dial, where the load of level flight points left.
fn angle(g: f64) -> f32 {
    let [least, most] = SCALE;
    let from_level = g.clamp(least, most) - 1.0;
    (from_level * DEG_PER_G - 90.0).to_radians() as f32
}

/// Draws the dial on the present layer; touching it does `touched`.
pub(super) fn draw(
    ui: &mut Ui<'_, '_, Act>,
    suite: &Suite,
    centre: Point,
    radius: f32,
    touched: Act,
) {
    // A window beside the compass has room for a smaller dial only.
    let part = radius / RADIUS;
    let [figures, words] = if part > 0.9 {
        [FlightCaps::READOUT, FlightCaps::LABEL]
    } else {
        [FlightCaps::VALUE, FlightCaps::UNIT]
    };
    ui.canvas.disc(centre, radius, GROUND);
    let [least, most] = SCALE;
    let [negative, positive] = LIMITS;
    for [from, to] in [[least, negative], [positive, most]] {
        let start = angle(from);
        let sweep = [start, angle(to) - start];
        ui.canvas.arc(centre, radius - 3.5, sweep, 5.0, Theme::RED);
    }
    for fifth in -10..=20_i8 {
        let g = f64::from(fifth) / 5.0;
        let outer = radius - 1.0;
        if fifth % 5 != 0 {
            let along = [outer - 13.5 * part, outer];
            mark(ui, centre, angle(g), along, 1.2, Theme::WHITE);
            continue;
        }
        let along = [outer - 27.5 * part, outer];
        mark(ui, centre, angle(g), along, 3.3 * part, Theme::WHITE);
        let style = flight(figures, Theme::WHITE).of(GroupId::Dynamics);
        let at = polar(centre, 85.5 * part, angle(g));
        ui.canvas.text(at, style, &format!("{g:.0}"));
    }
    let small = flight(words, Theme::WHITE);
    for (y, text) in [(-34.0, "G UNITS"), (34.0, "PRESS TO RESET")] {
        let at = pt(centre.x, centre.y + y * part);
        ui.canvas.text(at, small, text);
    }
    if let Some(recorded) = suite.flight.g_extremes {
        for g in recorded {
            ui.canvas.placed(centre, angle(g), |c| {
                let (tip, base, half) = (-123.0 * part, -136.0 * part, 7.0 * part);
                let extreme = [pt(0.0, tip), pt(half, base), pt(-half, base)];
                c.edged_polygon(&extreme, Theme::WHITE, 1.0, Theme::BLACK);
            });
        }
    }
    if let Some(attitude) = suite.sensed.attitude {
        let turned = angle(attitude.normal_g);
        ui.canvas.placed(centre, turned, |c| hand(c, part));
    }
    ui.hit(Rect::centred(centre, radius * 1.8, radius * 1.8), touched);
}

/// The hand, up; it ends round a little behind the centre.
fn hand(c: &mut Canvas<'_>, part: f32) {
    let right = [(4.7, -103.0), (4.7, 1.0), (3.4, 4.0)];
    let left = right.iter().rev().map(|(x, y)| (-x, *y));
    let outline: Vec<_> = std::iter::once((0.0, -113.0))
        .chain(right)
        .chain(std::iter::once((0.0, 5.3)))
        .chain(left)
        .map(|(x, y): (f32, f32)| pt(x * part, y * part))
        .collect();
    c.edged_polygon(&outline, Theme::WHITE, 1.0, Theme::BLACK);
}
