//! The replies of the transponder.
//!
//! The simulator does not tell of them. They are played: one for every turn of one airport's
//! radar, while the transponder in the aircraft is in a state to answer it. Whether a radar
//! reaches the aircraft is not known, so it is answered wherever the aircraft is.

use crate::settings::MODE;
use crate::variables::Record;

/// The radar of an airport turns once in this time, seconds. Those of Simulate do too.
const TURN_S: f64 = 4.8;
/// How long the beam is on the aircraft, seconds. The time is only looked at with the frames
/// of the simulator, so it is longer than a real one.
const BEAM_S: f64 = 0.2;
/// The states of the simulator's transponder that answer.
const ON: f64 = 3.0;
const ALTITUDE: f64 = 4.0;
/// A bus with less gives the transponder no power, volts, as it gives the avionics none.
const LEAST_VOLTS: f64 = 9.0;

/// Whether the transponder answers a radar now, `uptime_s` after the avionics came on.
pub(super) fn replying(record: &Record, uptime_s: f64) -> bool {
    let number = |name| record.flight.number(name);
    let answers = match number(MODE.0) {
        Some(state) if state == ON => true,
        // On the ground it is left to radars for the ground.
        Some(state) if state == ALTITUDE => !record.flight.flag("SIM ON GROUND"),
        // Off, in standby, under test, on the ground, or not told of.
        _ => false,
    };
    let volts = number("ELECTRICAL BUS VOLTAGE:1");
    let powered = volts.is_none_or(|volts| volts >= LEAST_VOLTS);
    // The beam comes at the end of each turn, and not in the moment the power does.
    answers && powered && uptime_s.rem_euclid(TURN_S) >= TURN_S - BEAM_S
}
