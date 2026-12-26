//! The built-in demonstration, in which everything may be done.

use sim3x_avionics::Suite;
use sim3x_avionics::command::Command;
use sim3x_avionics::demo::Flier;
use sim3x_panel::Shown;

use super::aboard::{Aboard, Answer};
use super::error::WalkError;

/// Seconds the avionics have to do what was asked.
const DOES_S: f64 = 0.1;

/// An aircraft that is as it was before after each press.
pub(super) struct Demonstration {
    flier: Flier,
    before: Suite,
    /// Something was asked since it was put back.
    disturbed: bool,
}

impl Demonstration {
    pub(super) fn new() -> Self {
        let mut flier = Flier::touring();
        flier.standby = true;
        flier.suite.insert_new_card();
        flier.fly(1.0);
        Self {
            before: flier.suite.clone(),
            flier,
            disturbed: false,
        }
    }

    #[cfg(test)]
    pub(super) const fn suite(&self) -> &Suite {
        &self.flier.suite
    }
}

impl Aboard for Demonstration {
    fn shown(&self) -> Option<Shown<'_>> {
        Some((&self.flier.suite, &self.flier.world))
    }

    fn ask_blocking(&mut self, command: Command) -> Answer {
        self.disturbed = true;
        let before = self.flier.suite.clone();
        if let Err(refusal) = self.flier.ask(command.clone()) {
            return Answer::Refused(format!("{refusal:?}"));
        }
        if self.flier.suite == before {
            return match command {
                Command::Set(_) => Answer::AlreadySo,
                _ => Answer::NoEffect,
            };
        }
        self.flier.fly(DOES_S);
        Answer::Done
    }

    fn put_back_blocking(&mut self) -> Result<(), WalkError> {
        if std::mem::take(&mut self.disturbed) {
            self.flier.suite = self.before.clone();
        }
        Ok(())
    }

    fn go_on_blocking(&mut self) -> Result<(), WalkError> {
        Ok(())
    }
}
