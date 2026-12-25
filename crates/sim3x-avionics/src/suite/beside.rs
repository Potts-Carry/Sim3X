//! The units beside the display.
//!
//! The suite holds what the display last heard from them. Who tells it that is lent to it for
//! the length of a [step](super::Suite::step_with) and is no part of its state.

use crate::sensed::Sensed;

use super::radios::Transponder;

/// Speaks for the units beside the display.
///
/// A unit that cannot be heard is no error: what was heard last stays as it is.
pub trait Beside {
    /// Brings `heard` to what the display hears from the transponder `dt_s` seconds after the
    /// last time. It is asked once in each step, and `sensed` is what the display takes from
    /// the sensors in that step.
    fn listen(&mut self, heard: &mut Transponder, sensed: &Sensed, dt_s: f64);
}

/// The units as the suite has them within itself. Their whole state is what the display hears.
#[derive(Debug, Clone, Copy, Default)]
pub struct BuiltIn;

impl Beside for BuiltIn {
    fn listen(&mut self, heard: &mut Transponder, sensed: &Sensed, dt_s: f64) {
        heard.step(sensed, dt_s);
    }
}
