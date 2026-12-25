//! The timers and the logs.

use crate::suite::timers::Motion;
use crate::suite::{Suite, engine, logs};

impl Suite {
    pub(in crate::suite) fn keep_time(&mut self, dt_s: f64) {
        let speed = self
            .sensed
            .gps
            .map(|fix| fix.ground_speed_kt)
            .or(self.sensed.air.map(|air| air.ias_kt));
        let speed_kt = speed.unwrap_or(0.0);
        let motion = Motion {
            speed_kt,
            on_ground: self.sensed.on_ground,
        };
        self.timers.step(motion, dt_s);
        // Without a tachometer the flight itself tells that the engine runs.
        let rpm = self.sensed.engine.rpm;
        let progress = logs::Progress {
            at: self.sensed.gps.map(|fix| fix.at),
            speed_kt,
            track_deg: self.sensed.gps.map_or(0.0, |fix| fix.track_deg),
            utc_s: self.sensed.utc_s,
            airport: self.nearest_airport.as_ref().map(|a| a.ident.as_str()),
            engine_runs: rpm.map_or(self.timers.flying, |rpm| rpm > engine::RUNNING_RPM),
            flying: self.timers.flying,
        };
        self.logs.step(&progress, &self.settings.track, dt_s);
        self.proximity.follow(&self.fms.user_points);
    }
}
