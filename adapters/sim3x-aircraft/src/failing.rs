//! What a unit that has failed no longer takes in, so that it has to begin again when it is
//! repaired: the attitude reference finds its level, the data link waits for the next
//! broadcast.

use sim3x_avionics::sensed::failures::{AttitudeFailure, Failure, Failures};

use crate::Readings;

/// What of `readings` the units take in with the `failures` there are at `uptime_s`.
pub(crate) fn taken_in<'a>(
    failures: &Failures,
    uptime_s: f64,
    mut readings: Readings<'a>,
) -> Readings<'a> {
    for failure in failures.failed(uptime_s) {
        match failure {
            Failure::Adahrs | Failure::Attitude(AttitudeFailure::Lost) => {
                readings.sensors.attitudes = &[];
            }
            _ if failure.stops_weather() => readings.ground_weather = None,
            _ => {}
        }
    }
    readings
}
