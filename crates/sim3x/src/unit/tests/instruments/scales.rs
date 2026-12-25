//! The measures of what stands on the two tapes and beside them, as the full size figures of
//! the guide show them.

use sim_glass::{Rgba8, Theme};

use sim3x_avionics::command::{Command, Select};

use super::super::album::flying::descend;
use super::super::painted::{Mark, Shape};
use super::{Crew, full, layout};
use crate::unit::style::PLATE;

/// The tape whose left edge a part is measured from.
#[derive(Debug, Clone, Copy)]
enum On {
    Airspeed,
    Altitude,
}

/// Where a part reaches: from the edge of its tape to its left and right, and from the
/// aircraft symbol to its top and foot.
type Reach = [f32; 4];

/// An end of a part that is cut off and not seen, or that moves.
const HIDDEN: f32 = f32::NAN;

/// What is on the tapes: its name, the pages of the figures, its tape, its colour, its shape
/// and where it reaches.
const PARTS: [(&str, &str, On, Rgba8, Shape, Reach); 15] = [
    (
        "true airspeed",
        "48",
        On::Airspeed,
        PLATE,
        Shape::Filled,
        [0.0, -167.5, 98.0, HIDDEN],
    ),
    (
        "ground speed",
        "48",
        On::Airspeed,
        PLATE,
        Shape::Filled,
        [0.0, HIDDEN, 98.0, 167.5],
    ),
    (
        "readout of the airspeed",
        "48",
        On::Airspeed,
        Theme::BLACK,
        Shape::Filled,
        [8.5, -35.0, 90.5, 35.0],
    ),
    (
        "mark of ten knots, beside the ranges",
        "48",
        On::Airspeed,
        Theme::WHITE,
        Shape::Filled,
        [82.0, HIDDEN, 88.0, HIDDEN],
    ),
    (
        "mark of five knots, beside the ranges",
        "48",
        On::Airspeed,
        Theme::WHITE,
        Shape::Filled,
        [85.0, HIDDEN, 88.0, HIDDEN],
    ),
    (
        "altitude a descent ends at",
        "48, 82",
        On::Altitude,
        PLATE,
        Shape::Filled,
        [43.5, -193.5, 121.5, -174.0],
    ),
    (
        "selected altitude, its mark",
        "48, 82, 307",
        On::Altitude,
        Theme::CYAN,
        Shape::Filled,
        [3.8, -161.3, 12.0, -143.7],
    ),
    (
        "readout of the altitude",
        "48, 82",
        On::Altitude,
        Theme::BLACK,
        Shape::Filled,
        [6.0, -29.5, 92.5, 29.5],
    ),
    (
        "bug of the selected altitude",
        "48, 82",
        On::Altitude,
        Theme::CYAN,
        Shape::Filled,
        [1.5, HIDDEN, 10.5, HIDDEN],
    ),
    (
        "mark of the minimums",
        "48, 82",
        On::Altitude,
        Theme::CYAN,
        Shape::Filled,
        [6.4, HIDDEN, 15.0, HIDDEN],
    ),
    (
        "vertical deviation, behind its letter",
        "48, 60, 82",
        On::Altitude,
        PLATE,
        Shape::Filled,
        [-20.0, -119.5, HIDDEN, HIDDEN],
    ),
    (
        "vertical deviation, line across the middle",
        "14, 47, 60, 61",
        On::Altitude,
        Theme::WHITE,
        Shape::Filled,
        [-20.0, -0.6, 0.0, 0.6],
    ),
    (
        "vertical deviation, first circle",
        "48, 60, 82",
        On::Altitude,
        Theme::WHITE,
        Shape::Ring(4.8),
        [-10.3, -80.0, -10.3, -80.0],
    ),
    (
        "vertical deviation, last circle",
        "48, 60, 82",
        On::Altitude,
        Theme::WHITE,
        Shape::Ring(4.8),
        [-10.3, 80.0, -10.3, 80.0],
    ),
    (
        "vertical deviation, a preview",
        "60, 61, 76",
        On::Altitude,
        Theme::WHITE,
        Shape::Filled,
        [-16.8, HIDDEN, -3.8, HIDDEN],
    ),
];

/// A descent ahead, with an altitude and minimums near the one flown.
fn crew() -> Crew {
    let mut crew = full();
    descend(&mut crew, 6.5);
    let altitude = crew.flier.altitude_ft;
    for select in [
        Select::Altitude((altitude / 100.0).round() * 100.0 + 100.0),
        Select::Minimums(Some((altitude / 10.0).round() * 10.0 - 120.0)),
    ] {
        crew.flier.send(Command::Select(select));
    }
    crew.pass(0.5);
    crew
}

fn reach(mark: &Mark, on: On) -> Reach {
    let at = layout();
    let edge = match on {
        On::Airspeed => at.airspeed.x,
        On::Altitude => at.altitude.x,
    };
    let ends = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
    mark.at.iter().fold(ends, |[l, t, r, b], corner| {
        let (x, y) = (corner.x - edge, corner.y - at.centre.y);
        [l.min(x), t.min(y), r.max(x), b.max(y)]
    })
}

#[test]
fn the_tapes_have_the_measures_of_the_figures() {
    let painted = crew().painted();
    let mut amiss = Vec::new();
    for (part, page, on, colour, shape, wanted) in PARTS {
        let marks = painted.iter();
        let marks = marks.filter(|mark| mark.shape == shape && mark.colour == colour);
        let found: Vec<_> = marks.map(|mark| reach(mark, on)).collect();
        let fits = |(at, wanted): (&f32, f32)| wanted.is_nan() || (at - wanted).abs() < 0.2;
        if !found.iter().any(|found| found.iter().zip(wanted).all(fits)) {
            amiss.push(format!(
                "{part}, page {page}: {wanted:?} is none of {found:.1?}"
            ));
        }
    }
    assert!(amiss.is_empty(), "{amiss:#?}");
}

#[test]
fn the_circles_of_the_course_deviation_are_as_large_as_those_beside_the_tape() {
    let mut crew = full();
    super::set_up(&mut crew, |pfd| pfd.lateral_deviation = true);
    crew.pass(0.2);
    let centre = layout().centre;
    let mut rings = crew.painted();
    rings.retain(|mark| mark.shape == Shape::Ring(4.8) && mark.colour == Theme::WHITE);
    rings.retain(|mark| (mark.at[0].y - centre.y - 144.6).abs() < 0.1);
    let across: Vec<f32> = rings.iter().map(|ring| ring.at[0].x - centre.x).collect();
    assert_eq!(across, [-80.0, -40.0, 40.0, 80.0], "page 48");
}

#[test]
fn the_marks_of_the_airspeed_can_be_told_from_every_range() {
    // On page 48 they lighten the green and darken the white of the flaps, which is as wide
    // as half the ranges.
    let crew = full();
    let ias = crew.flier.suite.sensed.air.unwrap().ias_kt as f32;
    let flaps = crew.flier.suite.aircraft.speeds.full_flaps_kt as f32;
    let mut counted = [0; 3];
    for mark in crew.painted() {
        let [left, top, right, foot] = reach(&mark, On::Airspeed);
        let across = [left, right] == [88.0, 93.0] || [left, right] == [93.0, 98.0];
        if mark.shape != Shape::Filled || !across || foot - top > 2.0 {
            continue;
        }
        let kt = ias - (top + foot) / 2.0 / 4.0;
        let white = left < 90.0 && kt < flaps + 0.1;
        let wanted = if white { Theme::BLACK } else { Theme::WHITE };
        let seen = Rgba8 {
            a: 255,
            ..mark.colour
        };
        assert_eq!(seen, wanted, "{kt} at {left}");
        assert!((40..=110).contains(&mark.colour.a));
        counted[if white {
            0
        } else {
            usize::from(left < 90.0) + 1
        }] += 1;
    }
    assert!(counted.iter().all(|marks| *marks > 2), "{counted:?}");
}
