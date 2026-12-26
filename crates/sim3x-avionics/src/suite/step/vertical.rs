//! The descent along the flight plan.

use crate::suite::Suite;
use crate::suite::alerts::Sound;
use crate::suite::vnav::VnavEvent;

impl Suite {
    /// Goes on with the descent, and tells the crew of it.
    pub(in crate::suite) fn follow_descent(&mut self) {
        let fix = self.sensed.gps;
        // Only a descent asks for the legs that cannot be flown.
        let descends = self.vnav.profile.is_some();
        let unflown = descends.then(|| self.unflown_legs(&self.fms));
        let unflown = unflown.unwrap_or_default();
        let altitude_ft = self.flight.altitude_ft;
        let event = self
            .vnav
            .step(&self.fms, fix.as_ref(), altitude_ft, &unflown);
        self.fms.navigator.no_descent = self.vnav.limit;
        let event = event.filter(|_| self.vnav.messages);
        self.advisories.follow_descent(&self.vnav, event);
        if event == Some(VnavEvent::Approaching) {
            self.alerts.play(Sound::VerticalTrack);
        }
    }
}
