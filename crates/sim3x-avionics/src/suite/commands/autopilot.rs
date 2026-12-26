//! The keys of the mode controller.

use crate::navdata::NavDb;
use crate::refusal::Refusal;
use crate::suite::Suite;
use crate::suite::afcs::AfcsKey;
use crate::suite::beside::Beside;
use crate::suite::nav::NavSource;

impl Suite {
    /// Whether the director would do something with `key` now.
    #[must_use]
    pub fn would_take(&self, key: AfcsKey) -> bool {
        self.aircraft.has_own_autopilot() && self.afcs.clone().press(key, &self.situation()).is_ok()
    }

    /// Presses a key on a copy of the director, which is kept if the key did something.
    pub(in crate::suite) fn press(
        &mut self,
        key: AfcsKey,
        db: &dyn NavDb,
        beside: &mut dyn Beside,
    ) -> Result<(), Refusal> {
        if !self.aircraft.has_own_autopilot() {
            return Err(Refusal::NotInstalled);
        }
        let mut afcs = self.afcs.clone();
        afcs.press(key, &self.situation())?;
        self.go_on_with(afcs);
        if key == AfcsKey::TakeoffGoAround && !self.sensed.on_ground {
            self.go_missed(db, beside);
        }
        Ok(())
    }

    /// Going around on an approach with guidance starts its missed approach.
    fn go_missed(&mut self, db: &dyn NavDb, beside: &mut dyn Beside) {
        let mut fms = self.fms.clone();
        // Not on the missed approach itself, nor on the way to an approach only loaded.
        let on_approach = fms.approach_active() && !fms.on_missed();
        let steers = self.nav.cdi.is_guided();
        if on_approach && steers && fms.fly_missed(self.here(), db, beside).is_ok() {
            self.fms = fms;
            self.show(NavSource::Gps, None, beside);
            self.navigate(beside);
        }
    }
}
