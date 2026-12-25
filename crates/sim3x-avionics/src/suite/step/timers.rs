//! The timers.

use crate::suite::Suite;
use crate::suite::timers::Motion;

impl Suite {
    pub(in crate::suite) fn keep_time(&mut self, dt_s: f64) {
        let motion = Motion {
            speed_kt: self.speed_kt(),
            on_ground: self.sensed.on_ground,
        };
        self.timers.step(motion, dt_s);
    }

    /// The speed over the ground, or that through the air where it is not known.
    pub(in crate::suite) fn speed_kt(&self) -> f64 {
        let speed = self
            .sensed
            .gps
            .map(|fix| fix.ground_speed_kt)
            .or(self.sensed.air.map(|air| air.ias_kt));
        speed.unwrap_or(0.0)
    }
}
