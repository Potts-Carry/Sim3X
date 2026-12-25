//! The flight plans as the power comes back.

use crate::navdata::NavDb;
use crate::suite::Suite;

impl Suite {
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
