//! One setting for two altimeters: what the pilot sets on this one the standby takes over,
//! and the other way round.

use serde::{Deserialize, Serialize};

#[cfg(test)]
mod tests;

/// Seconds a setting that came from the standby is marked after it last changed.
const MARKED_S: f64 = 2.0;
/// Seconds the standby has to take over a setting. One that has not by then does not follow.
const ANSWER_S: f64 = 2.0;
/// Settings nearer to each other than this are the same, inches of mercury.
const SAME_INHG: f64 = 0.005;

/// What is under way between the two.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
enum Exchange {
    /// Nothing: whichever is changed next is the one to follow.
    #[default]
    Idle,
    /// The standby is to take over a setting, and has not yet.
    Asking {
        /// The setting, inches of mercury.
        inhg: f64,
        /// Seconds left for it.
        left_s: f64,
    },
}

/// The synchronisation of the two altimeters.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct BaroSync {
    /// The settings of this altimeter and of the standby's as they last were.
    known: Option<[f64; 2]>,
    exchange: Exchange,
    marked_s: f64,
}

fn differ(a: f64, b: f64) -> bool {
    (a - b).abs() > SAME_INHG
}

impl BaroSync {
    /// The setting the standby is to take over, inches of mercury, while it has not.
    #[must_use]
    pub fn asked(&self) -> Option<f64> {
        match self.exchange {
            Exchange::Idle => None,
            Exchange::Asking { inhg, .. } => Some(inhg),
        }
    }

    /// This altimeter's setting is following that of the standby.
    #[must_use]
    pub fn follows(&self) -> bool {
        self.marked_s > 0.0
    }

    /// Compares `ours` with the setting of the `standby` after `dt_s`. Gives the setting to
    /// take over here, if the standby's was changed. Settings that differ without either
    /// having been changed are left as they are.
    pub(super) fn step(
        &mut self,
        enabled: bool,
        ours: f64,
        standby: Option<f64>,
        dt_s: f64,
    ) -> Option<f64> {
        self.marked_s = (self.marked_s - dt_s).max(0.0);
        let Some(theirs) = standby.filter(|_| enabled) else {
            *self = Self::default();
            return None;
        };
        let [was_ours, was_theirs] = self.known.unwrap_or([ours, theirs]);
        self.known = Some([ours, theirs]);
        if differ(ours, was_ours) {
            self.exchange = Exchange::Asking {
                inhg: ours,
                left_s: ANSWER_S,
            };
            self.marked_s = 0.0;
        }
        if let Exchange::Asking { inhg, left_s } = self.exchange {
            // Until it has caught up, what it shows is an answer to an earlier turn of the
            // knob here.
            let left_s = left_s - dt_s;
            self.exchange = if differ(inhg, theirs) && left_s > 0.0 {
                Exchange::Asking { inhg, left_s }
            } else {
                Exchange::Idle
            };
            return None;
        }
        if !differ(theirs, was_theirs) || !differ(theirs, ours) {
            return None;
        }
        self.known = Some([theirs, theirs]);
        self.marked_s = MARKED_S;
        Some(theirs)
    }
}
