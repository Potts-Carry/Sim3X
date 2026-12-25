//! What the avionics' sensors read.

use sim3x_avionics::sensed::{NavGuidance, Sensed, Servos};

use super::Aircraft;
use crate::Sensing;

fn sensed(aircraft: &Aircraft) -> Sensed {
    Sensing::default().sense(&aircraft.record(), Servos::default(), 1.0, 0.02)
}

#[test]
fn every_reading_finds_its_place_and_its_sign() {
    let sensed = sensed(&Aircraft::flying());
    let air = sensed.air.unwrap();
    assert_eq!([air.ias_kt, air.pressure_alt_ft], [104.0, 3_450.0]);
    assert_eq!(air.oat_c, Some(8.5));
    let attitude = sensed.attitude.unwrap();
    assert_eq!([attitude.pitch_deg, attitude.roll_deg], [2.5, -10.0]);
    assert_eq!(attitude.heading_deg, Some(57.0));
    assert_eq!([attitude.turn_rate_dps, attitude.normal_g], [-1.9, 1.02]);
    let gps = sensed.gps.unwrap();
    assert_eq!([gps.at.lat_deg, gps.at.lon_deg], [39.1295, -75.466]);
    assert_eq!([gps.altitude_ft, gps.ground_speed_kt], [3_520.0, 112.0]);
    assert_eq!([gps.track_deg, gps.vertical_fpm], [41.0, 300.0]);
    assert_eq!(sensed.utc_s, Some(1_777_915_205.0), "since 1970");
    assert_eq!(sensed.engine.rpm, Some(2_310.0));
    assert_eq!(sensed.engine.flaps_deg, Some(10.0));
    assert!(sensed.servos.available && !sensed.on_ground);
}

#[test]
fn what_the_aircraft_lacks_is_missing_and_not_zero() {
    let mut aircraft = Aircraft::flying();
    let engine = sensed(&aircraft).engine;
    assert_eq!([engine.oil_psi, engine.fuel_left_gal], [None, None]);
    assert_eq!(engine.fuel_right_gal, Some(19.5));
    aircraft.numbers.remove("PLANE PITCH DEGREES");
    aircraft.numbers.remove("ELEVATOR POSITION");
    aircraft.set("PRESSURE ALTITUDE", f64::NAN);
    let sensed = sensed(&aircraft);
    assert!(sensed.attitude.is_none() && sensed.air.is_none());
    assert!(!sensed.servos.available && sensed.gps.is_some());
    assert_eq!(sensed.nav, [None, None]);
}

#[test]
fn the_trim_is_a_share_of_its_travel_to_either_side() {
    let mut aircraft = Aircraft::flying();
    assert_eq!(sensed(&aircraft).engine.pitch_trim, Some(0.15));
    aircraft.set("ELEVATOR TRIM POSITION", -3.0);
    assert_eq!(sensed(&aircraft).engine.pitch_trim, Some(-0.2));
    aircraft.numbers.remove("ELEVATOR TRIM DOWN LIMIT");
    assert_eq!(sensed(&aircraft).engine.pitch_trim, None);
}

/// The simulator tells the acceleration without gravity: in a turn that is flown well it is
/// what the bank gives, and the ball stays where it is.
#[test]
fn the_ball_moves_by_what_gravity_does_not_explain() {
    let lateral = |bank_left: f64, across_g: f64| {
        let mut aircraft = Aircraft::flying();
        aircraft.set("PLANE PITCH DEGREES", 0.0);
        aircraft.set("PLANE BANK DEGREES", bank_left);
        aircraft.set("ACCELERATION BODY X", across_g * 32.174);
        sensed(&aircraft).attitude.unwrap().lateral_g
    };
    assert!(lateral(-30.0, 0.5).abs() < 1e-9, "a turn to the right");
    assert!(lateral(30.0, -0.5).abs() < 1e-9, "a turn to the left");
    assert!(
        (lateral(0.0, 0.1) - 0.1).abs() < 1e-9,
        "pushed to the right"
    );
    assert!(lateral(-10.0, 0.0) < -0.1, "slipping to the right");
}

#[test]
fn the_climb_is_that_of_the_pressure_altitude() {
    let mut aircraft = Aircraft::flying();
    let mut sensing = Sensing::default();
    let mut climbs = |by_ft: f64, frames: u32| {
        let mut vs_fpm = 0.0;
        for _ in 0..frames {
            let at = aircraft.numbers["PRESSURE ALTITUDE"];
            aircraft.set("PRESSURE ALTITUDE", at + by_ft);
            let sensed = sensing.sense(&aircraft.record(), Servos::default(), 1.0, 0.02);
            vs_fpm = sensed.air.unwrap().vs_fpm;
        }
        vs_fpm
    };
    assert!((climbs(0.2, 300) - 600.0).abs() < 1.0);
    assert_eq!(climbs(500.0, 1), 0.0, "it was put there");
}

#[test]
fn the_receivers_give_a_localizer_and_a_range() {
    let mut aircraft = Aircraft::flying();
    for (name, value) in [
        ("NAV HAS NAV:1", 1.0),
        ("NAV HAS LOCALIZER:1", 1.0),
        ("NAV ACTIVE FREQUENCY:1", 110_300.0),
        ("NAV LOCALIZER:1", 17.0),
        ("NAV RADIAL ERROR:1", 2.0),
        ("NAV GS FLAG:1", 1.0),
        // As the simulator says it 0.3 degrees below the beam.
        ("NAV GLIDE SLOPE ERROR:1", -0.3),
        ("NAV HAS NAV:2", 1.0),
        ("NAV HAS LOCALIZER:2", 0.0),
        ("NAV ACTIVE FREQUENCY:2", 113_400.0),
        ("NAV RADIAL:2", -20.0),
        ("NAV HAS DME:2", 1.0),
        ("NAV DME:2", 7.5),
    ] {
        aircraft.set(name, value);
    }
    let ident = ("NAV IDENT:1".to_owned(), "IDOV".to_owned());
    aircraft.words.extend([ident]);
    let [localizer, range] = sensed(&aircraft).nav.map(Option::unwrap);
    assert_eq!((localizer.khz, localizer.ident.as_str()), (110_300, "IDOV"));
    let expected = NavGuidance::Localizer {
        course_deg: 17.0,
        right_deg: 2.0,
        up_deg: Some(0.3),
    };
    assert_eq!(localizer.guidance, expected);
    assert_eq!(localizer.dme_nm, None);
    assert_eq!(range.guidance, NavGuidance::Vor { radial_deg: 340.0 });
    assert_eq!((range.khz, range.dme_nm), (113_400, Some(7.5)));
}

#[test]
fn the_markers_are_counted_from_the_outer_one() {
    let hears = |state: f64| {
        let mut aircraft = Aircraft::flying();
        aircraft.set("MARKER BEACON STATE", state);
        sensed(&aircraft).marker
    };
    let heard = [0.0, 1.0, 2.0, 3.0].map(hears);
    assert_eq!(heard, [None, Some(0), Some(1), Some(2)]);
}
