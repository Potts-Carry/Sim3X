//! One step of the avionics: which part works after which.
//!
//! Each part has what it does in a step in a file of its own; here is their order.

mod alerts;
mod around;
mod autopilot;
mod plan;
mod sensors;
mod timers;

use crate::navdata::NavDb;
use crate::sensed::{Navigator, Sensed};

use super::Suite;

/// Longest step the laws and the timers are run over, seconds. More time than this between
/// two steps is an interruption, not a flight.
const LONGEST_STEP_S: f64 = 1.0;

impl Suite {
    /// Takes new sensor data `dt_s` after the last and works everything out again.
    pub fn step(&mut self, sensed: Sensed, dt_s: f64, db: &dyn NavDb) {
        let dt_s = if dt_s.is_finite() {
            dt_s.clamp(0.0, LONGEST_STEP_S)
        } else {
            0.0
        };
        self.sensed = sensed;
        self.sensed.discard_invalid();
        let probes = self.aircraft.engine.probes;
        probes.keep_fitted(&mut self.sensed.engine);
        if !self.aircraft.navigators.external {
            // The transponder then has a receiver of its own, which finds what this one does.
            self.sensed.navigator = Navigator {
                fix: self.sensed.gps,
                ..Navigator::default()
            };
        }
        self.power_display(dt_s, db);
        self.receiver.step(&self.sensed);
        self.fms.navigator.lend_position(&mut self.sensed);
        self.status.stand_in(&mut self.sensed, dt_s);
        self.look_around(dt_s, db);
        self.share_baro(dt_s);
        self.flight
            .step(&self.sensed, self.selections.baro_inhg, dt_s);
        self.radios.step(&mut self.sensed, dt_s);
        self.nav.range(&self.sensed, db);
        self.navigate_with(Some(db));
        self.nav.measure(&self.sensed, db);
        self.go_on_gliding(dt_s, db);
        self.fly(dt_s);
        let reset = self.settings.engine.fuel_used_reset;
        self.engine
            .begin_flight(&self.sensed, self.timers.flying, reset);
        let burnt_gal = self.engine.step(
            (&self.sensed.engine, self.sensed.ages.engine_s),
            &self.aircraft,
            self.timers.flying,
            dt_s,
        );
        self.keep_time(dt_s);
        self.measure_cabin(dt_s);
        self.watch(dt_s, burnt_gal, db);
    }
}
