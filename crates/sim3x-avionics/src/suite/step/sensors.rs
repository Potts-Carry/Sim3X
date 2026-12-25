//! The sensors and the instruments beside the display.

use crate::suite::Suite;

impl Suite {
    /// Keeps the altimeter and that of the standby on one setting.
    pub(in crate::suite) fn share_baro(&mut self, dt_s: f64) {
        let standby = self.sensed.standby.and_then(|standby| standby.baro_inhg);
        let ours = self.selections.baro_inhg;
        let taken = self
            .baro_sync
            .step(self.settings.pfd.baro_sync, ours, standby, dt_s);
        if let Some(inhg) = taken {
            self.selections.set_baro(inhg);
        }
    }
}
