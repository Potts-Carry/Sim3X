//! Readings that nothing new has come for.

use sim3x_avionics::sensed::{Ages, Sensed};

/// `sensed` as it was, `ago_s` seconds later.
pub(super) fn aged(sensed: &Sensed, ago_s: f64) -> Sensed {
    Sensed {
        ages: Ages {
            air_s: ago_s,
            attitude_s: ago_s,
            standby_s: ago_s,
            gps_s: ago_s,
            engine_s: ago_s,
            nav_s: [ago_s; 2],
            servos_s: ago_s,
        },
        ..sensed.clone()
    }
}
