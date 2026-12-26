//! When a display on the computer of the simulator is shown the avionics: with every frame, or
//! evenly with every second one or so of a simulator that is faster than any screen.

#[cfg(test)]
mod tests;

use std::time::{Duration, Instant};

use super::frames::Frames;

/// States closer together than this in the mean are more than a display is to draw: 80 a
/// second. It is about the mean alone. A frame that comes early is shown like any other.
const LEAST: Duration = Duration::from_micros(12_500);
/// To show more of the frames again they must be this far apart: a simulator at the border
/// would else go to and fro.
const ENOUGH: Duration = Duration::from_micros(13_200);
/// While no frame comes a state is shown this often all the same: the display sees that its
/// host is there, and how old the readings grow. No frame that is only late falls behind it,
/// or the display would be drawing the state before when the new one comes.
const ALONE: Duration = Duration::from_millis(100);

/// When the displays on this computer are shown a state.
#[derive(Debug)]
pub(super) struct Near {
    shown: Option<Instant>,
    /// The frames that have come since.
    came: u32,
    /// Of so many frames one is shown.
    one_of: u32,
}

impl Default for Near {
    fn default() -> Self {
        Self {
            shown: None,
            came: 0,
            one_of: 1,
        }
    }
}

impl Near {
    /// Another one of the simulator's `frames` came.
    pub(super) fn frame(&mut self, frames: &Frames) {
        self.came = self.came.saturating_add(1);
        let fewer = self.one_of.saturating_sub(1);
        if frames.apart() * self.one_of < LEAST {
            self.one_of = self.one_of.saturating_add(1);
        } else if fewer > 0 && frames.apart() * fewer >= ENOUGH {
            self.one_of = fewer;
        }
    }

    /// The next state waits for nothing.
    pub(super) const fn show_at_once(&mut self) {
        self.shown = None;
    }

    /// Whether a state is to be shown `now`.
    pub(super) fn is_due(&self, now: Instant) -> bool {
        let silent = |shown| now.saturating_duration_since(shown) >= ALONE;
        self.came >= self.one_of || self.shown.is_none_or(silent)
    }

    /// One is shown `now`.
    pub(super) const fn shown(&mut self, now: Instant) {
        self.shown = Some(now);
        self.came = 0;
    }
}
