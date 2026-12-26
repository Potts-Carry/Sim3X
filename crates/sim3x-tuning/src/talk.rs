//! A talk key.

#[cfg(test)]
mod tests;

use sim3x_lines::{Seconds, StuckKey};

/// A talk key: for how long it has been held. One that is held for longer than a limit counts
/// as stuck, and is ignored until it is let go. The limit is the unit's own.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct TalkKey(Option<f64>);

impl TalkKey {
    /// It is held or not, `step_s` seconds after the last time. The step in which it goes down
    /// is not time of it.
    pub fn follow(&mut self, is_down: bool, step_s: f64) {
        self.0 = is_down.then(|| self.0.map_or(0.0, |for_s| for_s + step_s));
    }

    /// It has been held for `limit_s`.
    pub fn is_stuck(self, limit_s: f64) -> bool {
        self.0.is_some_and(|for_s| for_s >= limit_s)
    }

    /// It is held, and not for too long.
    pub fn sends(self, limit_s: f64) -> bool {
        self.0.is_some() && !self.is_stuck(limit_s)
    }

    /// What a line says of it while it is stuck. The display has a limit of its own for its
    /// message, so it is told the time too.
    pub fn stuck(self, limit_s: f64) -> Option<StuckKey> {
        self.is_stuck(limit_s).then(|| StuckKey {
            held: self.0.and_then(|for_s| Seconds::new(for_s).ok()),
        })
    }
}
