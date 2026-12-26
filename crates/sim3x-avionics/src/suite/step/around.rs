//! What the database has about the place the aircraft is at.

use crate::navdata::{NavDb, PointKind};
use crate::suite::glide::{Glide, Start};
use crate::suite::messages::Installed;
use crate::suite::safe::SafeAltitudes;
use crate::suite::{AROUND_EVERY_S, Suite};

impl Suite {
    /// What the database has about the place the aircraft is at.
    pub(in crate::suite) fn look_around(&mut self, dt_s: f64, db: &dyn NavDb) {
        self.since_around_s += dt_s;
        let due = self.since_around_s >= AROUND_EVERY_S;
        if due {
            self.since_around_s = 0.0;
            self.installed = Installed::look(&self.fms, db);
        }
        let Some(fix) = self.sensed.gps else {
            self.flight.above_ground_ft = None;
            self.safe = SafeAltitudes::default();
            return;
        };
        self.flight.above_ground_ft = fix
            .altitude_ft
            .zip(db.terrain_ft(fix.at))
            .map(|(altitude, ground)| (altitude - ground).max(0.0));
        if fix.altitude_ft.is_none() {
            // Nobody knows how far it would glide.
            self.glide = Glide::default();
        }
        if !due {
            return;
        }
        self.flight.variation_deg = db.variation_deg(fix.at);
        self.nearest_airport = db.nearest(PointKind::Airport, fix.at, 1).into_iter().next();
        if let Some(altitude_ft) = fix.altitude_ft {
            let start = Start {
                at: fix.at,
                altitude_ft,
                track_deg: fix.track_deg,
                wind: self.flight.wind,
            };
            self.look_at_glide(start, db);
        }
        let leg_end = self.fms.leg.as_ref().and_then(|leg| leg.to.place());
        self.safe = SafeAltitudes::from(fix.at, leg_end, db);
    }
}
