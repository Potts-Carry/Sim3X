//! The traffic pattern of a runway: the way to turn on to each of its ends.

use sim_glass::{Canvas, MapProjection, Point, Rgba8, polar, pt};

use sim3x_avionics::navdata::{Runway, RunwayEnd, Traffic};

const LINE: Rgba8 = Rgba8::rgb(0, 132, 255);
const ARROW: Rgba8 = Rgba8::rgb(0, 224, 255);
/// The length of a leg as a part of the runway, and the least and the most of it, pixels.
const LEG: f32 = 0.19;
const LEG_PX: [f32; 2] = [16.0, 46.0];

/// Draws the last of the downwind leg, the base leg and the final approach to each end whose
/// traffic is published.
pub(super) fn draw(c: &mut Canvas<'_>, runway: &Runway, map: &MapProjection) {
    let [a, b] = runway.ends.each_ref();
    let at = |end: &RunwayEnd| map.project(end.threshold.lat_deg, end.threshold.lon_deg);
    let (from, to) = (at(a), at(b));
    let [least, most] = LEG_PX;
    let leg = (from.x - to.x).hypot(from.y - to.y) * LEG;
    let leg = leg.clamp(least, most);
    for end in [a, b] {
        if let Some(turns) = end.traffic {
            pattern(c, at(end), map.screen_angle(end.course_deg), turns, leg);
        }
    }
}

fn pattern(c: &mut Canvas<'_>, threshold: Point, course: f32, turns: Traffic, leg: f32) {
    let side = match turns {
        Traffic::Left => -std::f32::consts::FRAC_PI_2,
        Traffic::Right => std::f32::consts::FRAC_PI_2,
    };
    let ahead = |from: Point, px: f32| polar(from, px, course);
    let aside = |from: Point, px: f32| polar(from, px, course + side);
    // Beside the runway, which is not to be hidden.
    let last = aside(ahead(threshold, -leg * 0.6), leg * 0.18);
    let base = aside(last, leg);
    let downwind = ahead(base, leg);
    c.path(&[downwind, base, last, ahead(last, leg * 0.5)], 2.4, LINE);
    let tip = ahead(last, leg * 1.35);
    let foot = ahead(last, leg * 0.45);
    let half = leg * 0.3;
    c.polygon(&[tip, aside(foot, half), aside(foot, -half)], ARROW);
    c.disc(pt(last.x, last.y), 1.2, LINE);
}
