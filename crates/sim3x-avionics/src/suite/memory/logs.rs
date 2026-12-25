//! The logs and the waypoints with circles as the power comes back.

use crate::suite::Suite;
use crate::suite::logs::Logs;
use crate::suite::proximity::Proximity;

impl Suite {
    pub(in crate::suite) fn recall_logs(&mut self, kept: Option<Logs>) {
        self.logs = kept.unwrap_or_default().sound();
    }

    pub(in crate::suite) fn recall_proximity(&mut self, kept: Option<Proximity>) {
        self.proximity = kept.unwrap_or_default().sound();
    }
}
