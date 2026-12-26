//! What the avionics' sensors read.

use sim3x_avionics::sensed::{NavGuidance, Sensed, Servos, Traffic};

use super::Aircraft;
use crate::sense;

fn sensed(aircraft: &Aircraft) -> Sensed {
    sense(&aircraft.record(), Servos::default(), 1.0)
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
    assert_eq!(
        [gps.altitude_ft.unwrap(), gps.ground_speed_kt],
        [3_520.0, 112.0]
    );
    assert_eq!([gps.track_deg, gps.vertical_fpm.unwrap()], [41.0, 300.0]);
    assert_eq!(sensed.utc_s, Some(1_777_915_205.0), "since 1970");
    assert_eq!(sensed.engine.rpm, Some(2_310.0));
    assert_eq!(sensed.engine.flaps_deg, Some(10.0));
    assert!(sensed.servos.available && !sensed.on_ground);
}

/// The user's aircraft is at 3,520 ft, where its pressure altitude is 3,450 ft.
#[test]
fn the_altitude_of_another_aircraft_is_that_of_its_transponder() {
    let mut record = Aircraft::flying().record();
    record.traffic = vec![Traffic {
        altitude_ft: Some(4_520.0),
        ..Traffic::default()
    }];
    let heard = sense(&record, Servos::default(), 100.0).traffic.unwrap();
    assert_eq!(heard[0].altitude_ft, Some(4_450.0));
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
fn a_battery_that_is_drained_has_amperes_below_zero() {
    let mut aircraft = Aircraft::flying();
    assert_eq!(sensed(&aircraft).engine.amps, None);
    // As recorded of a Cessna: its engine stopped, and running. A charge was never seen.
    for (load, amps) in [(26.6, -26.6), (0.0, 0.0), (-7.0, 7.0)] {
        aircraft.set("ELECTRICAL BATTERY LOAD", load);
        let shown = sensed(&aircraft).engine.amps.unwrap();
        assert_eq!(shown, amps, "a load of {load}");
        assert!(shown != 0.0 || shown.is_sign_positive());
    }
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

/// As recorded in a climb of 200 feet a minute: the pressure altitude leaves the climb by up to
/// twelve feet and comes back to it.
#[test]
fn a_jump_of_the_pressure_altitude_is_no_climb() {
    let mut aircraft = Aircraft::flying();
    aircraft.set("VERTICAL SPEED", 200.0);
    for off_ft in [0.0, 6.1, 4.5, 3.1, 12.4, 10.1, 7.7, 5.4, 0.0] {
        aircraft.set("PRESSURE ALTITUDE", 4_805.0 + off_ft);
        let air = sensed(&aircraft).air.unwrap();
        assert_eq!((air.pressure_alt_ft, air.vs_fpm), (4_805.0 + off_ft, 200.0));
    }
}

/// A climb rate is only as good as the air data it belongs to: one that is lost takes the other
/// readings with it, and is not shown as a level flight.
#[test]
fn without_air_data_there_is_no_climb() {
    for name in ["VERTICAL SPEED", "PRESSURE ALTITUDE", "AIRSPEED INDICATED"] {
        let mut aircraft = Aircraft::flying();
        aircraft.set(name, f64::NAN);
        assert_eq!(sensed(&aircraft).air, None, "{name} is no number");
        aircraft.numbers.remove(name);
        assert_eq!(sensed(&aircraft).air, None, "{name} is missing");
    }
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

/// How often the transponder begins to answer in 48 seconds, which are ten turns of a radar.
fn replies(aircraft: &Aircraft) -> usize {
    let record = aircraft.record();
    let lit = |frame: u32| {
        let uptime_s = 100.0 + f64::from(frame) / 30.0;
        let sensed = sense(&record, Servos::default(), uptime_s);
        sensed.units.replying
    };
    (0..48 * 30)
        .filter(|frame| lit(frame + 1) && !lit(*frame))
        .count()
}

#[test]
fn a_transponder_that_can_answer_a_radar_does_at_each_of_its_turns() {
    let mut aircraft = Aircraft::flying();
    assert_eq!(replies(&aircraft), 0, "the aircraft tells of none");
    // Off, standby, test, on, with altitude, on the ground.
    for (state, answered) in [(0, 0), (1, 0), (2, 0), (3, 10), (4, 10), (5, 0)] {
        aircraft.set("TRANSPONDER STATE:1", f64::from(state));
        assert_eq!(replies(&aircraft), answered, "in state {state}");
    }
    aircraft.set("TRANSPONDER STATE:1", 4.0);
    aircraft.set("ELECTRICAL BUS VOLTAGE:1", 27.9);
    assert_eq!(replies(&aircraft), 10);
    aircraft.set("ELECTRICAL BUS VOLTAGE:1", 0.4);
    assert_eq!(replies(&aircraft), 0, "it has no power");
    aircraft.set("ELECTRICAL BUS VOLTAGE:1", 27.9);
    aircraft.set("SIM ON GROUND", 1.0);
    assert_eq!(replies(&aircraft), 0, "with altitude, and on the ground");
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

/// The standard atmosphere has 25.84 inches of mercury and 7.1 degrees at 4,000 feet, where
/// 100 knots of indicated airspeed are 106.
#[test]
fn the_standby_has_the_simulators_gyros_and_reckons_with_the_air_outside() {
    let mut aircraft = Aircraft::flying();
    let standby = |aircraft: &Aircraft| sense(&aircraft.record(), Servos::default(), 1.0).standby;
    assert_eq!(standby(&aircraft), None, "it has none");
    for (name, value) in [
        ("AMBIENT PRESSURE", 25.84),
        ("AMBIENT TEMPERATURE", 7.08),
        ("AIRSPEED TRUE", 106.1),
        ("ATTITUDE INDICATOR PITCH DEGREES", -3.0),
        ("ATTITUDE INDICATOR BANK DEGREES", 11.0),
        ("HEADING INDICATOR", 59.0),
        ("AIRSPEED INDICATED", 0.0),
    ] {
        aircraft.set(name, value);
    }
    let standby = standby(&aircraft).unwrap();
    let (air, attitude) = (standby.air.unwrap(), standby.attitude.unwrap());
    assert!((air.ias_kt - 100.0).abs() < 0.5, "{air:?}");
    assert!((air.pressure_alt_ft - 4_000.0).abs() < 5.0, "{air:?}");
    assert_eq!([attitude.pitch_deg, attitude.roll_deg], [3.0, -11.0]);
    assert_eq!(attitude.heading_deg, Some(59.0));
}

#[test]
fn the_angle_of_attack_is_a_part_of_the_stalls() {
    let mut aircraft = Aircraft::flying();
    let aoa = |aircraft: &Aircraft| sensed(aircraft).air.unwrap().aoa;
    assert_eq!(aoa(&aircraft), None, "it does not tell");
    aircraft.set("ZERO LIFT ALPHA", -2.0);
    aircraft.set("STALL ALPHA", 16.0);
    for (angle, part) in [(-2.0, 0.0), (7.0, 0.5), (16.0, 1.0), (70.0, 2.0)] {
        aircraft.set("INCIDENCE ALPHA", angle);
        assert_eq!(aoa(&aircraft), Some(part));
    }
    // On the ground the vane hangs down, which is no failure.
    aircraft.set("AIRSPEED INDICATED", 10.0);
    assert_eq!(aoa(&aircraft), Some(0.0));
    aircraft.set("STALL ALPHA", -2.0);
    assert_eq!(aoa(&aircraft), None);
}
