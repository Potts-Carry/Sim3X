//! A line between two units, as its receiver judges it.

#[cfg(test)]
mod tests;

use crate::UnitState;
use crate::elapsed::{is_within, later};

/// The limits of a line.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineLimits {
    /// The line is broken when nothing was heard for so long, seconds. With zero it is broken
    /// in the first step without a message.
    pub broken_after_s: f64,
}

/// A line at its receiver. There may be more states one day.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[non_exhaustive]
pub enum Line {
    /// Nothing has been heard yet, however long ago the line was made.
    #[default]
    Unknown,
    /// What was heard last may still be used.
    Healthy {
        /// The time since something was heard, seconds.
        quiet_for_s: f64,
    },
    /// Nothing has been heard for too long.
    Broken,
}

impl Line {
    /// Whether what was heard last may still be used.
    pub const fn is_healthy(self) -> bool {
        matches!(self, Self::Healthy { .. })
    }

    /// Follows the line, `step_s` after the last time: what its sender is doing, and whether a
    /// message has come in this step. One from a sender that is not heard, as
    /// [`UnitState::is_heard`] says, counts as none.
    pub fn follow(
        &mut self,
        sender: UnitState,
        has_message: bool,
        step_s: f64,
        limits: &LineLimits,
    ) {
        *self = match *self {
            _ if has_message && sender.is_heard() => Self::Healthy { quiet_for_s: 0.0 },
            Self::Healthy { quiet_for_s } => {
                let quiet_for_s = later(quiet_for_s, step_s);
                if is_within(quiet_for_s, limits.broken_after_s) {
                    Self::Healthy { quiet_for_s }
                } else {
                    Self::Broken
                }
            }
            same => same,
        };
    }
}
