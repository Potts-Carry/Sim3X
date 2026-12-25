//! The flight plans and their descent as the power goes and comes back.

use crate::navdata::NavDb;
use crate::suite::Suite;
use crate::suite::fms::{Fms, PlanMemory};

impl Suite {
    /// The plans to be kept. Where the aircraft has landed tells which of them is flown.
    pub(in crate::suite) fn kept_plans(&self) -> PlanMemory {
        let on_ground = !self.timers.flying;
        let landed = self.sensed.gps.filter(|_| on_ground).map(|fix| fix.at);
        self.fms.memory(landed)
    }

    pub(in crate::suite) fn recall_plans(&mut self, kept: Option<PlanMemory>) {
        let plans = kept.unwrap_or_default();
        self.fms = Fms::remembering(self.aircraft.navigators, plans);
    }

    pub(in crate::suite) fn recall_vertical(&mut self, messages: Option<bool>) {
        if let Some(messages) = messages {
            self.vnav.messages = messages;
        }
    }

    /// Takes the procedures of the flight plans as `db` has them, and tells the crew when one
    /// is no longer in it. With a database that is not in force on the day of the flight this
    /// would throw away what the crew has planned, and the memory would keep it so.
    pub fn look_up_plans(&mut self, db: &dyn NavDb) {
        if self.fms.look_up_again(db) {
            let told = "Procedures not in the database were taken out of flight plans";
            self.alerts.tell(told, self.sensed.uptime_s);
        }
    }
}
