//! When a display on the computer of the simulator is shown the avionics: with every frame, up to
//! the most pictures a second that it is worth drawing.

#[cfg(test)]
mod tests;

use std::time::{Duration, Instant};

use super::frames::Frames;

/// The mean time between two states of faster frames: a little over 120 a second, so that a
/// simulator that is held to 120 is shown whole. The next usual rate is 144. It would bring the
/// states 1.4 ms closer together, and a picture costs about 7 ms of a processor, which is all
/// the time between two of 144: a display could not keep up, evenly or at all.
const LEAST: Duration = Duration::from_micros(8_200);
/// The most of the frames' time that is kept when a state is shown. It is less than a state
/// needs, so that none is shown twice without a frame.
const REST: Duration = LEAST.saturating_sub(Duration::from_nanos(1));
/// While no frame comes a state is shown this often all the same: the display sees that its
/// host is there, and how old the readings grow. No frame that is only late falls behind it,
/// or the display would be drawing the state before when the new one comes.
const ALONE: Duration = Duration::from_millis(100);

/// When the displays on this computer are shown a state.
#[derive(Debug, Default)]
pub(super) struct Near {
    shown: Option<Instant>,
    /// The time of the frames that no state has used up. Each counts for the mean time between
    /// two and not for its own, so that one that comes early is shown like any other.
    unused: Duration,
}

impl Near {
    /// Another one of the simulator's `frames` came.
    pub(super) fn frame(&mut self, frames: &Frames) {
        self.unused = self.unused.saturating_add(frames.apart());
    }

    /// The next state waits for nothing.
    pub(super) const fn show_at_once(&mut self) {
        self.shown = None;
    }

    /// Whether a state is to be shown `now`.
    pub(super) fn is_due(&self, now: Instant) -> bool {
        let silent = |shown| now.saturating_duration_since(shown) >= ALONE;
        self.unused >= LEAST || self.shown.is_none_or(silent)
    }

    /// One is shown `now`. What is left of the time goes to the next one: of frames a little
    /// faster than [`LEAST`] a few are left out, and not every second one.
    pub(super) fn shown(&mut self, now: Instant) {
        self.shown = Some(now);
        self.unused = self.unused.saturating_sub(LEAST).min(REST);
    }
}
