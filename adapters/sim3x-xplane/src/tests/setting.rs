//! What goes back to the radios, the transponder and the altimeter.

use sim3x_avionics::Suite;
use sim3x_avionics::suite::radios::TransponderMode;

use super::{Datarefs, text};
use crate::Settings;

fn suite() -> Suite {
    Suite::new(sim3x_avionics::aircraft::c172s("N642SP"))
}

/// The datarefs as the panel sets them, and the commands it gives.
fn set(suite: &Suite) -> (Datarefs, Vec<String>) {
    let mut datarefs = Datarefs::default();
    let mut commands = Vec::new();
    for datagram in Settings::of(suite).datagrams() {
        if datagram.starts_with(b"CMND\0") {
            commands.push(text(&datagram[5..]));
        } else {
            datarefs.take(&datagram);
        }
    }
    (datarefs, commands)
}

#[test]
fn the_radios_the_code_and_the_altimeter_are_set_as_on_the_panel() {
    let mut suite = suite();
    suite.radios.com[0].active_khz = 118_005;
    suite.radios.nav[1].standby_khz = 113_450;
    suite.selections.baro_inhg = 30.12;
    suite.radios.transponder.set_code(0o4_271).unwrap();
    let (datarefs, commands) = set(&suite);
    let radio = |name: &str| datarefs.get(&format!("sim/cockpit2/radios/actuators/{name}"));
    assert_eq!(radio("com1_frequency_hz_833"), 118_005.0);
    let standby = suite.radios.com[1].standby_khz as f32;
    assert_eq!(radio("com2_standby_frequency_hz_833"), standby);
    assert_eq!(radio("nav2_standby_frequency_hz"), 11_345.0);
    assert_eq!(radio("transponder_code"), 4_271.0);
    let altimeter = "sim/cockpit2/gauges/actuators/barometer_setting_in_hg_pilot";
    assert_eq!(datarefs.get(altimeter), 30.12);
    assert!(commands.is_empty());
}

#[test]
fn the_transponder_answers_as_the_panel_says() {
    let mut suite = suite();
    let mode = |suite: &Suite| {
        let (datarefs, commands) = set(suite);
        let mode = datarefs.get("sim/cockpit2/radios/actuators/transponder_mode");
        (mode, commands.len())
    };
    assert_eq!(mode(&suite), (3.0, 0), "with altitude");
    suite.sensed.on_ground = true;
    assert_eq!(mode(&suite), (5.0, 0), "on the ground");
    suite.radios.transponder.mode = TransponderMode::Standby;
    assert_eq!(mode(&suite), (1.0, 0));
    suite.radios.transponder.mode = TransponderMode::On;
    suite.radios.transponder.ident_s = 18.0;
    assert_eq!(mode(&suite), (2.0, 1));
    suite.radios.transponder.ident_s = 16.9;
    assert_eq!(mode(&suite), (2.0, 0), "X-Plane times the pulse");
}
