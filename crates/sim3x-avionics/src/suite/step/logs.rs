//! The logs and the waypoints with circles round them.

use crate::suite::{Suite, engine, logs};

impl Suite {
    /// Goes on with the logs, once the timers know whether the aircraft flies.
    pub(in crate::suite) fn keep_logs(&mut self, dt_s: f64) {
        // Without a tachometer the flight itself tells that the engine runs.
        let rpm = self.sensed.engine.rpm;
        let progress = logs::Progress {
            at: self.sensed.gps.map(|fix| fix.at),
            speed_kt: self.speed_kt(),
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
