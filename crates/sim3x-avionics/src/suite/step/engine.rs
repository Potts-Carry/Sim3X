//! The engine monitor.

use crate::suite::Suite;

impl Suite {
    /// Goes on with the engine monitor. Gives the fuel burnt in the step, gallons.
    pub(in crate::suite) fn run_engine(&mut self, dt_s: f64) -> f64 {
        let reset = self.settings.engine.fuel_used_reset;
        self.engine
            .begin_flight(&self.sensed, self.timers.flying, reset);
        self.engine.step(
            (&self.sensed.engine, self.sensed.ages.engine_s),
            &self.aircraft,
            self.timers.flying,
            dt_s,
        )
    }
}
