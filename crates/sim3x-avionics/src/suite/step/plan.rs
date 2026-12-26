//! The flight plan and its lines.

use alloc::vec::Vec;

use crate::suite::Suite;
use crate::suite::beside::Beside;
use crate::suite::fms::{Aboard, LegLine};

impl Suite {
    /// Goes on along the plan.
    pub(in crate::suite) fn follow_plan(&mut self, beside: &mut dyn Beside) {
        let steered = self.fms.source;
        let attitude = self.sensed.attitude;
        let aboard = Aboard::of(&self.flight, &self.aircraft.autopilot, attitude);
        self.fms.step(&self.sensed, aboard, beside);
        if self.fms.source != steered {
            self.check_descent();
        }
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
