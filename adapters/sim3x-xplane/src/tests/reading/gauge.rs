//! The gauge of the angle of attack.

use super::{near, sensed};
use crate::tests::Datarefs;

#[test]
fn the_gauge_warns_of_the_stall_where_the_aircraft_does() {
    let mut datarefs = Datarefs::flying();
    let aoa = |datarefs: &Datarefs| sensed(datarefs).air.unwrap().aoa;
    assert_eq!(aoa(&datarefs), None, "the aircraft tells of no stall");
    datarefs.set("sim/aircraft/overflow/acf_stall_warn_alpha", 14.0);
    for (angle, part) in [(14.0, 0.85), (6.5, 0.45), (-1.937_5, 0.0), (-4.75, -0.15)] {
        datarefs.set("sim/cockpit2/gauges/indicators/AoA_pilot", angle);
        near(aoa(&datarefs).unwrap(), part);
    }
    datarefs.set("sim/cockpit2/gauges/indicators/AoA_pilot", 80.0);
    assert_eq!(aoa(&datarefs), Some(2.0));
    // On the ground the vane hangs down, which is no failure.
    datarefs.set("sim/cockpit2/gauges/indicators/airspeed_kts_pilot", 10.0);
    assert_eq!(aoa(&datarefs), Some(0.0));
    datarefs.set("sim/operation/failures/rel_AOA", 6.0);
    assert_eq!(aoa(&datarefs), None);
}

/// Steady flight of X-Plane 12.4.4's Cessna at 1 g with the flaps up: knots, and what the vane
/// showed. Its stall warning comes at 12 degrees, and it stalls at 48 kt.
#[test]
fn the_gauge_shows_the_share_of_the_lift_that_the_wing_gives() {
    let mut datarefs = Datarefs::flying();
    datarefs.set("sim/aircraft/overflow/acf_stall_warn_alpha", 12.0);
    let mut shown = |knots: f32, vane: f32| {
        datarefs.set("sim/cockpit2/gauges/indicators/airspeed_kts_pilot", knots);
        datarefs.set("sim/cockpit2/gauges/indicators/AoA_pilot", vane);
        sensed(&datarefs).air.unwrap().aoa.unwrap()
    };
    for (knots, vane) in [(62.4, 6.02), (80.0, 1.72), (90.0, 0.6), (100.0, -0.12)] {
        // It was lighter than the aircraft that stalls at that speed, by up to a fifth.
        let share = (48.0 / f64::from(knots)).powi(2);
        let lightest = 0.8 * share - 0.02;
        let part = shown(knots, vane);
        assert!((lightest..share + 0.02).contains(&part), "{knots}: {part}");
    }
}
