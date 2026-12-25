//! The fuel, the meters and the tanks as the power comes back.

use crate::suite::Suite;
use crate::suite::engine::EngineLog;
use crate::suite::settings::FuelUsedReset;
use crate::suite::tanks::TankTimer;

impl Suite {
    pub(in crate::suite) fn recall_engine(&mut self, kept: Option<EngineLog>) {
        if let Some(engine) = kept.filter(EngineLog::is_sound) {
            self.engine.restore(&engine);
        }
    }

    pub(in crate::suite) fn recall_tanks(&mut self, kept: Option<TankTimer>) {
        self.tanks = kept.unwrap_or_default().sound();
        if self.settings.engine.fuel_used_reset == FuelUsedReset::Auto {
            self.tanks.used_gal = 0.0;
        }
    }
}
