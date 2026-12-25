//! Altitudes that clear the ground around the aircraft and along its route.

use libm::ceil;
use serde::{Deserialize, Serialize};

use crate::earth::LatLon;
use crate::navdata::NavDb;

/// How far to each side the ground is looked at, nautical miles.
const REACH_NM: f64 = 10.0;
/// Distance between two looks at it, nautical miles.
const STEP_NM: f64 = 2.5;
/// Ground above this is cleared by the larger margin, feet.
const MOUNTAINS_FT: f64 = 5_000.0;
/// Farthest along the leg that is looked at, nautical miles.
const LEG_NM: f64 = 60.0;

/// Altitudes that clear the ground, feet above mean sea level.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct SafeAltitudes {
    /// Within ten nautical miles of the aircraft.
    pub around_ft: Option<f64>,
    /// Within ten nautical miles of the leg being flown.
    pub route_ft: Option<f64>,
}

impl SafeAltitudes {
    pub(super) fn from(at: LatLon, leg_end: Option<LatLon>, db: &dyn NavDb) -> Self {
        let steps = (REACH_NM / STEP_NM) as i32;
        let around = (-steps..=steps).map(|north| {
            let across = at.moved(0.0, f64::from(north) * STEP_NM);
            across_at(across, 90.0, db)
        });
        let route = leg_end.and_then(|end| {
            let course = at.course_deg(end);
            let along = ceil(at.distance_nm(end).min(LEG_NM) / STEP_NM) as i32;
            highest((0..=along).map(|step| {
                let on_leg = at.moved(course, f64::from(step) * STEP_NM);
                across_at(on_leg, course + 90.0, db)
            }))
        });
        Self {
            around_ft: highest(around).map(cleared),
            route_ft: route.map(cleared),
        }
    }
}

/// The highest of `grounds`. While one of them is unknown there is none: it could be that.
fn highest(mut grounds: impl Iterator<Item = Option<f64>>) -> Option<f64> {
    grounds.try_fold(f64::NEG_INFINITY, |high, ground| Some(high.max(ground?)))
}

/// The highest ground on a line through `at` toward `course_deg` and back.
fn across_at(at: LatLon, course_deg: f64, db: &dyn NavDb) -> Option<f64> {
    let steps = (REACH_NM / STEP_NM) as i32;
    highest((-steps..=steps).map(|step| {
        let place = at.moved(course_deg, f64::from(step) * STEP_NM);
        db.terrain_ft(place)
    }))
}

/// The altitude that clears `ground_ft`, to the next hundred feet up.
fn cleared(ground_ft: f64) -> f64 {
    let margin = if ground_ft > MOUNTAINS_FT {
        2_000.0
    } else {
        1_000.0
    };
    ceil((ground_ft + margin) / 100.0) * 100.0
}

#[cfg(test)]
mod tests {
    use alloc::boxed::Box;
    use alloc::vec;

    use super::*;
    use crate::command::Command;
    use crate::demo::{Flier, point};
    use crate::navdata::PointKind;
    use crate::suite::fms::PlanCommand;

    /// Long enough for the avionics to look around once more, seconds.
    const LOOKS_S: f64 = 6.0;

    /// Whether there is an altitude for the ground around the aircraft and one for its leg,
    /// with the ground unknown within two miles of the place `nm` away toward `course_deg`.
    fn known_with(course_deg: f64, nm: f64) -> [bool; 2] {
        let mut flier = Flier::at(270.0, 40.0, 90.0);
        let field = Box::new(point("KTST", PointKind::Airport, 0.0, 0.0));
        flier.send(Command::Plan(PlanCommand::DirectTo(field, None)));
        flier.world.uncharted = vec![(flier.at.moved(course_deg, nm), 2.0)];
        flier.fly(LOOKS_S);
        let safe = flier.suite.safe;
        [safe.around_ft, safe.route_ft].map(|ft| ft.is_some())
    }

    #[test]
    fn unknown_ground_leaves_no_altitude_that_clears_it() {
        assert_eq!(known_with(90.0, 80.0), [true, true], "beyond the leg");
        assert_eq!(known_with(270.0, 6.0), [false, true], "behind the aircraft");
        assert_eq!(known_with(90.0, 25.0), [true, false], "under the leg");
        assert_eq!(known_with(45.0, 6.0), [false, false], "beside both");
    }

    #[test]
    fn ground_is_cleared_by_more_in_the_mountains() {
        assert!((cleared(120.0) - 1_200.0).abs() < 1e-9);
        assert!((cleared(6_010.0) - 8_100.0).abs() < 1e-9);
    }
}
