//! The flight plan, its descent and the needle that shows them.

use alloc::vec::Vec;

use crate::navdata::NavDb;
use crate::suite::Suite;
use crate::suite::alerts::Sound;
use crate::suite::fms::{Aboard, LegLine};
use crate::suite::nav::{Airports, Around, SourceKind};
use crate::suite::vnav::VnavEvent;

impl Suite {
    pub(in crate::suite) fn navigate(&mut self) {
        self.navigate_with(None);
    }

    pub(in crate::suite) fn navigate_with(&mut self, db: Option<&dyn NavDb>) {
        let fix = self.sensed.gps;
        let variation = self.flight.variation_deg;
        let steered = self.fms.source;
        let attitude = self.sensed.attitude;
        let aboard = Aboard::of(&self.flight, &self.aircraft.autopilot, attitude);
        self.fms.step(&self.sensed, aboard);
        if self.fms.source != steered {
            self.check_descent();
        }
        let event = self
            .vnav
            .step(&self.fms, fix.as_ref(), self.flight.altitude_ft);
        self.fms.navigator.no_descent = self.vnav.limit;
        let event = event.filter(|_| self.vnav.messages);
        self.advisories.follow_descent(&self.vnav, event);
        if event == Some(VnavEvent::Approaching) {
            self.alerts.play(Sound::VerticalTrack);
        }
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

    /// The lines of the flight plan as they are drawn, for an aircraft that flies as this
    /// one does now.
    #[must_use]
    pub fn plan_lines(&self) -> Vec<LegLine> {
        let attitude = self.sensed.attitude;
        let aboard = Aboard::of(&self.flight, &self.aircraft.autopilot, attitude);
        self.fms.lines(self.flight.last_fix.as_ref(), aboard)
    }
}
