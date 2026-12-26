//! What the avionics get from a line.

use sim3x_avionics::Suite;
use sim3x_avionics::demo::World;
use sim3x_avionics::sensed::{NavGuidance, Sensed, Servos};
use sim3x_avionics::suite::radios::TransponderMode;

use super::Tree;
use crate::{ProtocolError, Record, Sensing, definitions, settings};

fn sensed(tree: &Tree) -> Sensed {
    Sensing::default().sense(&tree.record(), Servos::default(), 1.0, 0.02)
}

#[test]
fn flightgear_is_given_the_files_as_they_are_written_here() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("flightgear/Protocol");
    for definition in definitions() {
        let path = folder.join(definition.name);
        if std::env::var_os("SIM3X_WRITE_PROTOCOL").is_some() {
            std::fs::write(&path, &definition.text).unwrap();
        }
        let kept = std::fs::read_to_string(&path).unwrap();
        assert_eq!(kept, definition.text, "{}", path.display());
    }
}

#[test]
fn every_reading_finds_its_place() {
    let sensed = sensed(&Tree::flying());
    let air = sensed.air.unwrap();
    assert_eq!([air.ias_kt, air.pressure_alt_ft], [104.0, 3_450.0]);
    assert_eq!(air.oat_c, Some(8.5));
    let attitude = sensed.attitude.unwrap();
    assert_eq!([attitude.pitch_deg, attitude.roll_deg], [2.5, -10.0]);
    assert_eq!(attitude.heading_deg, Some(57.0));
    assert!((attitude.lateral_g - 0.1).abs() < 1e-9);
    assert!((attitude.normal_g - 1.0).abs() < 1e-9);
    let gps = sensed.gps.unwrap();
    assert_eq!([gps.at.lat_deg, gps.at.lon_deg], [39.1295, -75.466]);
    assert_eq!([gps.track_deg, gps.vertical_fpm.unwrap()], [41.0, 300.0]);
    assert_eq!(sensed.utc_s, Some(1_777_915_205.0));
    assert_eq!(sensed.engine.rpm, Some(2_310.0));
    assert!((sensed.engine.flaps_deg.unwrap() - 10.0).abs() < 1e-6);
    assert_eq!(
        sensed.engine.pitch_trim,
        Some(-0.1),
        "positive is nose up here"
    );
    assert!(sensed.servos.available && !sensed.on_ground);
}

#[test]
fn what_the_aircraft_lacks_is_missing_and_not_zero() {
    let sensed = sensed(&Tree::flying());
    assert_eq!(sensed.engine.oil_psi, None);
    assert_eq!(sensed.engine.fuel_left_gal, None);
    assert_eq!(sensed.nav, [None, None]);
    assert_eq!(sensed.traffic, Some(Vec::new()));
    let mut tree = Tree::flying();
    tree.set("/orientation/pitch-deg", "");
    tree.set("/instrumentation/altimeter/pressure-alt-ft", "nan");
    let sensed = super::reading::sensed(&tree);
    assert!(sensed.attitude.is_none() && sensed.air.is_none());
}

#[test]
fn a_localizer_and_a_range_guide_as_the_avionics_expect() {
    let mut tree = Tree::flying();
    for (name, value) in [
        ("in-range", "true"),
        ("nav-loc", "true"),
        ("nav-id", "IDOV"),
        ("frequencies/selected-mhz", "110.300003"),
        ("radials/target-radial-deg", "5"),
        ("radials/actual-deg", "187"),
        ("gs-in-range", "true"),
        ("gs-needle-deflection-deg", "-0.3"),
    ] {
        tree.set(&format!("/instrumentation/nav[0]/{name}"), value);
    }
    for (name, value) in [
        ("in-range", "true"),
        ("nav-loc", "false"),
        ("frequencies/selected-mhz", "113.4"),
        ("radials/actual-deg", "-20"),
    ] {
        tree.set(&format!("/instrumentation/nav[1]/{name}"), value);
    }
    tree.set("/instrumentation/dme/in-range", "true");
    tree.set("/instrumentation/dme/frequencies/selected-mhz", "113.4");
    tree.set("/instrumentation/dme/indicated-distance-nm", "7.5");
    let [localizer, range] = sensed(&tree).nav.map(Option::unwrap);
    assert_eq!((localizer.khz, localizer.ident.as_str()), (110_300, "IDOV"));
    // South-west of the runway's line, flying north: the beam is to the right.
    let expected = NavGuidance::Localizer {
        course_deg: 17.0,
        right_deg: 2.0,
        up_deg: Some(-0.3),
    };
    assert_eq!(localizer.guidance, expected);
    assert_eq!(localizer.dme_nm, None);
    assert_eq!(range.guidance, NavGuidance::Vor { radial_deg: 340.0 });
    assert_eq!(range.dme_nm, Some(7.5));
}

/// A real unit has been running before. The satellites tell of 300 feet a minute.
#[test]
fn the_vertical_speed_begins_with_that_of_the_satellites() {
    let altitude = "/instrumentation/altimeter/pressure-alt-ft";
    let satellites = "/velocities/vertical-speed-fps";
    let mut sensing = Sensing::default();
    let mut tree = Tree::flying();
    let mut climb = |tree: &Tree| {
        let sensed = sensing.sense(&tree.record(), Servos::default(), 1.0, 0.05);
        sensed.air.unwrap().vs_fpm
    };
    assert_eq!(climb(&tree), 300.0);
    // From then on it goes by the pressure alone.
    tree.set(satellites, -150);
    assert!((climb(&tree) - 275.0).abs() < 1e-6);
    tree.set(satellites, 5);
    tree.set(altitude, 9_000);
    assert_eq!(climb(&tree), 300.0, "it was put there");
    // Without a fix there is nothing to begin with.
    tree.set(satellites, "nan");
    tree.set(altitude, 3_000);
    assert_eq!(climb(&tree), 0.0);
    let mut told = 0.0;
    for frame in 1_u8..=11 {
        tree.set(altitude, 3_000.0 + 0.5 * f64::from(frame));
        told = climb(&tree);
    }
    assert!((told - 600.0).abs() < 1e-6, "{told}");
}

#[test]
fn a_blinking_marker_is_received_until_it_stays_dark() {
    let mut sensing = Sensing::default();
    let mut tree = Tree::flying();
    let mut hears = |lit: bool, dt_s| {
        tree.set("/instrumentation/marker-beacon/middle", lit);
        sensing
            .sense(&tree.record(), Servos::default(), 1.0, dt_s)
            .marker
    };
    assert_eq!(hears(false, 0.02), None);
    assert_eq!(hears(true, 0.02), Some(1));
    assert_eq!(hears(false, 0.4), Some(1), "between two blinks");
    assert_eq!(hears(false, 0.4), None);
}

#[test]
fn a_line_that_is_not_whole_or_not_ours_is_refused() {
    let line = Tree::flying().line();
    let cut = Record::read(&line.as_bytes()[..90]);
    assert_eq!(cut, Err(ProtocolError::CutOff { length: 90 }));
    let other = Record::read(b"FG1,2.5,3\n");
    assert_eq!(other, Err(ProtocolError::Foreign));
    let short = line.replacen('\t', "", 1);
    let refused = Record::read(short.as_bytes());
    assert!(
        matches!(refused, Err(ProtocolError::Values { expected, found }) if found + 1 == expected)
    );
}

#[test]
fn the_radios_and_the_code_go_back_as_flightgear_writes_them() {
    let mut suite = Suite::new(sim3x_avionics::aircraft::c172s("N642SP"));
    suite.radios.transponder.code = 0o4_271;
    let line = settings(&suite);
    let words: Vec<f64> = line
        .trim_end()
        .split('\t')
        .map(|w| w.parse().unwrap())
        .collect();
    let [_, input, taken] = definitions();
    assert_eq!(words.len(), taken.text.matches("<chunk>").count());
    assert_eq!(input.text.matches("<chunk>").count(), 4);
    let com = f64::from(suite.radios.com[0].active_khz) / 1_000.0;
    assert_eq!(words[0], com);
    assert_eq!(words[8], 4_271.0);
    assert_eq!(words[11], suite.selections.baro_inhg);
}

/// The mode knob of FlightGear's transponder, and its button for the identification.
fn knob_and_button(suite: &Suite) -> [f64; 2] {
    let line = settings(suite);
    let words: Vec<&str> = line.trim_end().split('\t').collect();
    [9, 10].map(|place: usize| words[place].parse().unwrap())
}

#[test]
fn a_transponder_that_cannot_send_silences_that_of_flightgear() {
    let mut suite = Suite::new(sim3x_avionics::aircraft::c172s("N642SP"));
    suite.radios.transponder.ident_s = 18.0;
    assert_eq!(knob_and_button(&suite), [5.0, 1.0]);
    suite.sensed.units.transponder_mute = true;
    for on_ground in [false, true] {
        suite.sensed.on_ground = on_ground;
        assert_eq!(knob_and_button(&suite), [1.0, 0.0], "standby, and no pulse");
    }
    suite.sensed.on_ground = false;
    suite.sensed.units.transponder_mute = false;
    assert_eq!(knob_and_button(&suite), [5.0, 1.0]);
}

#[test]
fn the_transponder_answers_as_the_panel_says() {
    let mut suite = Suite::new(sim3x_avionics::aircraft::c172s("N642SP"));
    assert_eq!(knob_and_button(&suite), [5.0, 0.0], "with altitude");
    suite.sensed.on_ground = true;
    assert_eq!(knob_and_button(&suite), [3.0, 0.0], "on the ground");
    suite.radios.transponder.mode = TransponderMode::Standby;
    assert_eq!(knob_and_button(&suite), [1.0, 0.0]);
    suite.radios.transponder.mode = TransponderMode::On;
    suite.radios.transponder.ident_s = 18.0;
    assert_eq!(knob_and_button(&suite), [4.0, 1.0]);
    suite.radios.transponder.ident_s = 16.9;
    assert_eq!(knob_and_button(&suite), [4.0, 0.0], "it times the pulse");
}

#[test]
fn the_avionics_hear_the_aircraft_around() {
    let mut tree = Tree::flying();
    for (name, value) in [
        ("valid", "true"),
        ("callsign", "N77"),
        ("position/latitude-deg", "39.2"),
        ("position/longitude-deg", "-75.4"),
        ("position/altitude-ft", "4100"),
        ("orientation/true-heading-deg", "210"),
    ] {
        tree.set(&format!("/ai/models/aircraft[2]/{name}"), value);
    }
    let mut suite = Suite::new(sim3x_avionics::aircraft::c172s("N642SP"));
    suite.step(sensed(&tree), 0.02, &World::default());
    let heard = suite.sensed.traffic.unwrap();
    let [other] = heard.as_slice() else {
        panic!("{heard:?}")
    };
    assert_eq!(
        (other.ident.as_str(), other.altitude_ft),
        ("N77", Some(4_100.0))
    );
}
