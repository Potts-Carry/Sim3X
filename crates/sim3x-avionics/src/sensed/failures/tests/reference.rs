//! What the attitude and heading reference gives when it was never calibrated, and what
//! becomes of the heading near iron.

use super::*;
use crate::sensed::{Attitude, Fault, FaultKind, Sensed, Unit};
use crate::suite::Reversion;

fn given(flier: &Flier) -> Option<Attitude> {
    flier.suite.sensed.attitude
}

/// The heading and whether it is doubtful.
fn heading(flier: &Flier) -> (Option<f64>, bool) {
    let attitude = given(flier).unwrap();
    (attitude.heading_deg, attitude.heading_doubtful)
}

fn on_wheels(sensed: &mut Sensed, ground_speed_kt: f64) {
    sensed.on_ground = true;
    sensed.gps.as_mut().unwrap().ground_speed_kt = ground_speed_kt;
}

fn stands(sensed: &mut Sensed) {
    on_wheels(sensed, 0.5);
}

fn switch(flier: &mut Flier, name: &str, on: bool) {
    assert!(flier.failures.switch(name, on), "{name}");
    flier.fly(0.2);
}

#[test]
fn a_reference_never_calibrated_gives_neither_attitude_nor_heading() {
    let fault = Fault {
        unit: Unit::Adahrs,
        kind: FaultKind::NotCalibrated,
    };
    for (standby, reversion) in [(false, Reversion::Failed), (true, Reversion::Standby)] {
        let mut flier = healthy();
        flier.standby = standby;
        switch(&mut flier, "attitude-not-calibrated", true);
        let suite = &flier.suite;
        assert_eq!(given(&flier).is_some(), standby);
        assert_eq!(suite.status.attitude, reversion);
        assert!(!suite.status.aligning, "it does not look for its level");
        assert!(suite.sensed.faults.contains(&fault));
        // The air data of the same unit need no calibration of its attitude.
        assert_eq!(suite.status.air, Reversion::Primary);
        switch(&mut flier, "attitude-not-calibrated", false);
        assert_eq!(flier.suite.status.attitude, Reversion::Primary);
    }
}

/// Iron near the magnetometer turns the needle of an aircraft that does not turn: the
/// heading it stands on is kept as long as it stands.
#[test]
fn an_anomaly_holds_the_heading_of_a_standing_aircraft_and_takes_it_from_a_moving_one() {
    let mut flier = healthy();
    flier.fault = stands;
    flier.fly(0.2);
    let stood_on = flier.heading();
    assert_eq!(heading(&flier), (Some(stood_on), false));
    switch(&mut flier, "magnetometer-disturbed", true);
    for _ in 0..5 {
        flier.heading_true += 4.0;
        flier.fly(0.1);
        assert_eq!(heading(&flier), (Some(stood_on), true));
    }
    // It taxies, and stands again.
    flier.fault = |sensed| on_wheels(sensed, 12.0);
    flier.fly(0.1);
    assert_eq!(heading(&flier), (None, false));
    flier.fault = stands;
    flier.fly(0.1);
    let stands_on = flier.heading();
    assert_eq!(heading(&flier), (Some(stands_on), true));
    // It turns where it stands.
    flier.fault = |sensed| {
        stands(sensed);
        sensed.attitude.as_mut().unwrap().turn_rate_dps = -1.5;
    };
    flier.fly(0.1);
    assert_eq!(heading(&flier), (None, false));
    flier.fault = stands;
    switch(&mut flier, "magnetometer-disturbed", false);
    assert_eq!(heading(&flier), (Some(flier.heading()), false));
}

#[test]
fn an_anomaly_in_flight_leaves_no_heading() {
    let mut flier = healthy();
    flier.standby = false;
    switch(&mut flier, "magnetometer-disturbed", true);
    assert_eq!(heading(&flier), (None, false));
    // The magnetometer is still heard.
    assert!(flier.suite.status.lacking.is_empty());
}
