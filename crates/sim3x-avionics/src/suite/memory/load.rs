//! The load as the power comes back.

use crate::suite::Suite;
use crate::suite::load::Load;

impl Suite {
    pub(in crate::suite) fn recall_load(&mut self, kept: Option<Load>) {
        let stations = self.load.stations_lb.len();
        if let Some(load) = kept.filter(|load| load.stations_lb.len() == stations) {
            self.load = load;
        }
    }
}
