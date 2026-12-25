//! The flight plans the windows on the screen work on.

use sim3x_avionics::Suite;
use sim3x_avionics::suite::fms::Navigation;

use super::super::act::{PlanWindow, Popup};
use super::super::planning::Worked;
use super::State;

impl State {
    /// The flight plan the window on top works on.
    pub(crate) fn worked_on(&self) -> Worked {
        Worked::beneath(&self.popups)
    }

    /// What the navigator flies whose plan the window on top works on.
    pub(crate) fn flown<'a>(&self, suite: &'a Suite) -> &'a Navigation {
        self.worked_on().flown(suite).unwrap_or(&suite.fms)
    }

    /// Closes the windows over the plan being worked on: all of them when it is the
    /// active one.
    pub(crate) fn back_to_plan(&mut self) {
        let stored = |popup: &Popup| {
            use PlanWindow::{Navigator, Options, Stored};
            matches!(popup, Popup::Plan(Stored(_) | Options(_) | Navigator))
        };
        let kept = self.popups.iter().rposition(stored);
        self.popups.truncate(kept.map_or(0, |last| last + 1));
        self.fresh_popup();
    }

    /// A flight plan that has come in is told in a window of its own, until it is answered:
    /// here, or on another display.
    pub(super) fn follow_received(&mut self, suite: &Suite) {
        self.popups.retain(|popup| match popup {
            Popup::Plan(PlanWindow::Received(worked)) => worked.received(suite).is_some(),
            _ => true,
        });
        let window = Popup::Plan(PlanWindow::Received(Worked::Active));
        let waits = Worked::Active.received(suite).is_some() && !self.starting;
        if waits && !self.popups.contains(&window) {
            self.open(window);
        }
    }
}
