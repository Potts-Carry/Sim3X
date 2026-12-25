//! The needle and the pointers.

use crate::navdata::NavDb;
use crate::suite::Suite;
use crate::suite::nav::{Airports, Around, SourceKind};

impl Suite {
    /// Turns the needle and the pointers to what they follow. A database is given with fresh
    /// samples of the receivers only.
    pub(in crate::suite) fn follow_source(&mut self, db: Option<&dyn NavDb>) {
        let variation = self.flight.variation_deg;
        let tuned = [0, 1].map(|n| self.receiver_kind(n).unwrap_or(SourceKind::Vor));
        let airports = Airports {
            nearest: self.nearest_airport.as_ref(),
            best: self.glide.pointed.as_ref(),
        };
        // Only a fresh receiver sample may cause an automatic source change.
        if let Some(db) = db {
            self.nav.switch_to_localizer(&self.sensed, &self.fms, db);
        }
        self.nav.step(
            &self.sensed,
            &self.fms,
            &mut self.selections,
            variation,
            Around { airports, tuned },
        );
    }
}
