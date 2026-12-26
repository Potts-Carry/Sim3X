//! The units beside the display.
//!
//! The suite holds what the display last heard from them. Who tells it that is lent to it for
//! the length of a [step](super::Suite::step_with) or a [command](super::Suite::command_with) and
//! is no part of its state.

pub use sim3x_lines::{RadioRequest, Refused};

use crate::sensed::Sensed;

use super::radios::{RadioView, Transponder};

/// Speaks for the units beside the display.
///
/// A unit that cannot be heard is no error: what was heard last stays as it is.
pub trait Beside {
    /// Brings `heard` to what the display hears from the transponder `dt_s` seconds after the
    /// last time. It is asked once in each step, and `sensed` is what the display takes from
    /// the sensors in that step.
    fn listen(&mut self, heard: &mut Transponder, sensed: &Sensed, dt_s: f64);

    /// Has a radio or the transponder do `request`, and brings `heard` to what the display hears
    /// of it afterwards. The next command finds that, however soon it comes.
    ///
    /// The list of the frequencies used lately is the display's own and is not to be changed.
    ///
    /// # Errors
    ///
    /// Returns why the unit has not done it. `heard` is then to be as it was. A command that is
    /// refused so is refused whole; a glide goes on without its frequency.
    fn tune(&mut self, heard: &mut RadioView<'_>, request: RadioRequest) -> Result<(), Refused>;
}

/// The units as the suite has them within itself. Their whole state is what the display hears.
#[derive(Debug, Clone, Copy, Default)]
pub struct BuiltIn;

impl Beside for BuiltIn {
    fn listen(&mut self, heard: &mut Transponder, sensed: &Sensed, dt_s: f64) {
        heard.step(sensed, dt_s);
    }

    fn tune(&mut self, heard: &mut RadioView<'_>, request: RadioRequest) -> Result<(), Refused> {
        heard.work(request)
    }
}
