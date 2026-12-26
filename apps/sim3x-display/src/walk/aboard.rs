//! The aircraft the display is worked in.

use sim3x_avionics::command::Command;
use sim3x_panel::Shown;

use super::error::WalkError;

/// What became of something the display asked of the avionics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Answer {
    /// It was done.
    Done,
    /// It was so already.
    AlreadySo,
    /// It was taken, and nothing in the avionics changed.
    NoEffect,
    /// The avionics refused, for this reason.
    Refused(String),
    /// It was not sent, because it belongs to this part of the aircraft.
    Held(&'static str),
    /// It was sent, and the avionics did not do it in time.
    Unanswered,
}

/// The aircraft the display is worked in.
pub(super) trait Aboard {
    /// The avionics as they are now. They stand still until something is asked of them or the
    /// walk goes on.
    fn shown(&self) -> Option<Shown<'_>>;

    /// Has the avionics do `command`, if that is allowed, and waits for it.
    fn ask_blocking(&mut self, command: Command) -> Answer;

    /// Undoes what was asked since the last time.
    fn put_back_blocking(&mut self) -> Result<(), WalkError>;

    /// Goes on to another place.
    fn go_on_blocking(&mut self) -> Result<(), WalkError>;
}
