//! Everything that warns the crew.

use crate::navdata::NavDb;
use crate::suite::advisories::Progress;
use crate::suite::hazards::Surroundings;
use crate::suite::{Suite, hazards};

impl Suite {
    pub(in crate::suite) fn watch(&mut self, dt_s: f64, burnt_gal: f64, db: &dyn NavDb) {
        let sounds = self.settings.sound;
        let altitude = self.flight.altitude_ft;
        let vs_fpm = self.sensed.air.map_or(0.0, |air| air.vs_fpm);
        self.alerts
            .watch_altitude(altitude, self.selections.altitude_ft, sounds.altitude, dt_s);
        self.alerts.watch_minimums(
            altitude,
            self.selections.minimums_ft,
            vs_fpm < 0.0,
            sounds.minimums,
        );
        let around = Surroundings {
            fix: self.sensed.gps.as_ref(),
            altitude_ft: altitude,
            pressure_altitude_ft: self.sensed.air.map(|air| air.pressure_alt_ft),
            vs_fpm,
            above_ground_ft: self.flight.above_ground_ft,
            on_ground: self.sensed.on_ground,
            traffic: self.sensed.traffic.as_deref(),
            service: self.sensed.traffic_service(),
            user_points: &self.fms.user_points,
            // Of a glide that leads to no airport the heights above the ground are called.
            destination: hazards::destination(&self.fms)
                .filter(|_| !self.emergency_glide.leads_nowhere()),
            terrain_failed: self.sensed.terrain_failed,
        };
        self.hazards
            .step(&around, &self.settings, db, &mut self.alerts, dt_s);
        let progress = Progress {
            fix: self.sensed.gps.as_ref(),
            fms: &self.fms,
            variation_deg: self.flight.variation_deg,
            tanks_due: self.tanks.step(
                self.timers.flying,
                (dt_s, burnt_gal),
                &self.settings.alarms,
            ),
            flying: self.timers.flying,
            uptime_s: self.sensed.uptime_s,
        };
        self.advisories
            .step(&progress, &self.settings.alarms, &mut self.alerts);
        let mut causes = self.status.causes(
            &self.sensed,
            &self.aircraft.engine,
            self.afcs.protection.enabled || !self.aircraft.has_own_autopilot(),
        );
        causes.extend(self.causes_of_units());
        self.alerts.hold(&causes);
        let messages = self.message_causes();
        self.alerts
            .hold_messages(&messages, self.sensed.uptime_s, dt_s);
    }
}
