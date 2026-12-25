//! How far apart the frames of the simulator are.

#[cfg(test)]
mod tests;

use std::time::{Duration, Instant};

/// How far apart 60 frames a second are, which every simulator is taken to have at first.
const OF_SIXTY: Duration = Duration::from_micros(16_667);
/// Frames farther apart than this in the mean come slower than 60 a second.
const SLOW: Duration = Duration::from_millis(18);
/// Slow ones must come closer together than this to be 60 a second again: a simulator at the
/// border would else go to and fro.
const SWIFT: Duration = Duration::from_micros(17_200);
/// How many frames the mean is taken over, about.
const OVER: u32 = 32;
/// No gap counts for more than this, or a single late frame would make 60 a second slow.
const MOST: Duration = Duration::from_millis(40);
/// The simulator stood still for a gap as long as this, which says nothing of its frames.
const STANDSTILL: Duration = Duration::from_millis(100);

/// The frames of a simulator, and whether they come slower than 60 a second.
#[derive(Debug)]
pub(super) struct Frames {
    /// The mean time between two of them.
    apart: Duration,
    /// When the last one came, unless the simulator has paused since.
    last: Option<Instant>,
    slow: bool,
}

impl Default for Frames {
    fn default() -> Self {
        Self {
            apart: OF_SIXTY,
            last: None,
            slow: false,
        }
    }
}

impl Frames {
    /// Another one came `at` this time.
    pub(super) fn came(&mut self, at: Instant) {
        let gap = self.last.map(|last| at.saturating_duration_since(last));
        self.last = Some(at);
        let Some(gap) = gap.filter(|gap| *gap < STANDSTILL) else {
            return;
        };
        self.apart = (self.apart * (OVER - 1) + gap.min(MOST)) / OVER;
        self.slow = self.apart > if self.slow { SWIFT } else { SLOW };
    }

    /// The simulator pauses: the time until its next frame does not count.
    pub(super) const fn pause(&mut self) {
        self.last = None;
    }

    /// The mean time between two of them.
    pub(super) const fn apart(&self) -> Duration {
        self.apart
    }

    /// Whether they come slower than 60 a second.
    pub(super) const fn are_slow(&self) -> bool {
        self.slow
    }
}
