//! The command line as a user types it.

use super::*;
use sim_glass_link::DEFAULT_PORT;
use sim3x_avionics::sensed::failures::SatelliteFailure;

fn parsed(words: &str) -> Arguments {
    let words = std::iter::once("sim3x-flightgear-host").chain(words.split_whitespace());
    Arguments::of(&command().try_get_matches_from(words).unwrap())
}

#[test]
fn the_command_line_is_sound() {
    command().debug_assert();
}

#[test]
fn everything_has_a_default() {
    let arguments = parsed("");
    assert_eq!(arguments, Arguments::default());
    assert!(arguments.records.ip().is_loopback());
    assert!(arguments.panel.ip().is_loopback());
    assert_eq!(arguments.panel.port(), DEFAULT_PORT);
}

#[test]
fn everything_can_be_told() {
    let arguments = parsed(
        "--records 0.0.0.0:7001 --servos-port 7002 --settings-port 7003 --panel [::1]:7004 \
         --folder unit --navdata a --navdata b --terrain hills --offline \
         --write-protocol fg --fault gps@90 --fault adahrs",
    );
    let expected = Arguments {
        records: "0.0.0.0:7001".parse().unwrap(),
        servos_port: 7_002,
        settings_port: 7_003,
        panel: "[::1]:7004".parse().unwrap(),
        folder: Some("unit".into()),
        navdata: vec!["a".into(), "b".into()],
        terrain: Terrain {
            folder: Some("hills".into()),
            offline: true,
        },
        install: Some("fg".into()),
        failures: vec![
            PlannedFailure {
                failure: Failure::Satellites(SatelliteFailure::Lost),
                after_s: 90.0,
            },
            PlannedFailure {
                failure: Failure::Adahrs,
                after_s: 0.0,
            },
        ],
    };
    assert_eq!(arguments, expected);
}

#[test]
fn what_cannot_be_is_refused() {
    for words in [
        "--servos-port 0",
        "--servos-port 70000",
        "--records 7001",
        "--fault wing",
        "--fault gps@soon",
    ] {
        let words = std::iter::once("sim3x-flightgear-host").chain(words.split_whitespace());
        assert!(command().try_get_matches_from(words).is_err());
    }
}
