//! Whether a unit is off, starting, working or failed.

#[cfg(test)]
mod tests;

use crate::Supply;
use crate::elapsed::{has_reached, is_within, later};

/// Why a unit has failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cause {
    /// It has a fault, or its check found one while it was starting. It works when that is
    /// gone.
    Fault,
    /// Its start took too long. It tries again only after it was off (assumed).
    NotStarted,
}

/// What a unit is doing.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum UnitState {
    /// Nobody has told of its supply yet.
    #[default]
    Unknown,
    /// It has no supply.
    Silent,
    /// The crew has put it out by its own key, and its supply is not known to be off.
    OffByKey,
    /// It has come on and does not work yet.
    Starting {
        /// The time since the step in which it came on, seconds.
        for_s: f64,
    },
    /// It works.
    Working,
    /// It is on and does not work.
    Failed(Cause),
}

impl UnitState {
    /// Whether what it sends is heard. A unit that has failed may still send, and say so, and
    /// one whose supply is unknown is taken to have it (both assumed).
    pub const fn is_heard(self) -> bool {
        !matches!(self, Self::Silent | Self::OffByKey | Self::Starting { .. })
    }
}

/// What a unit is subject to in one step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Condition {
    /// Its supply, after that was followed in the same step.
    pub supply: Supply,
    /// It has a fault that keeps it from working.
    pub is_faulty: bool,
}

/// The limits of a unit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UnitLimits {
    /// The time from coming on until it works, seconds.
    pub starts_in_s: f64,
    /// A start that has not ended by then has failed, seconds.
    pub fails_after_s: f64,
}

impl UnitLimits {
    /// The state of a unit that has been starting for so long. Of two limits passed in one
    /// step the earlier counts, and the end of the start if they are the same (assumed).
    fn starting(&self, for_s: f64, is_faulty: bool) -> UnitState {
        let is_over = has_reached(for_s, self.starts_in_s);
        let is_late = !is_within(for_s, self.fails_after_s);
        if is_faulty {
            UnitState::Failed(Cause::Fault)
        } else if is_over && !(is_late && self.fails_after_s < self.starts_in_s) {
            UnitState::Working
        } else if is_late {
            UnitState::Failed(Cause::NotStarted)
        } else {
            UnitState::Starting { for_s }
        }
    }
}

/// A unit as its supply, its own switch and its faults leave it, and how often it came on.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Unit {
    state: UnitState,
    /// Apart from the state, which without supply is silent either way.
    is_off_by_key: bool,
    times_on: u32,
}

impl Unit {
    /// A unit as its memory has it, before anybody tells of its supply: one that was put out
    /// last by its own key is off, whatever its supply will be. Without supply it is silent,
    /// and off again when that comes (assumed).
    pub const fn remembered(is_off_by_key: bool) -> Self {
        let state = if is_off_by_key {
            UnitState::OffByKey
        } else {
            UnitState::Unknown
        };
        Self {
            state,
            is_off_by_key,
            times_on: 0,
        }
    }

    /// What it is doing.
    pub const fn state(&self) -> UnitState {
        self.state
    }

    /// Whether it was put out last by its own key. It stays so through a loss of supply, and
    /// belongs in its memory.
    pub const fn is_off_by_key(&self) -> bool {
        self.is_off_by_key
    }

    /// How often it came on after having been off. The count begins again at zero after its
    /// last number, so it is only compared for being the same: when it is another, every age
    /// and everything that was held for a time begins anew.
    pub const fn times_on(&self) -> u32 {
        self.times_on
    }

    /// Its own key puts it out, at once.
    pub const fn switch_off(&mut self) {
        self.is_off_by_key = true;
        if !matches!(self.state, UnitState::Silent) {
            self.state = UnitState::OffByKey;
        }
    }

    /// Its own key puts it on: it starts in the next step in which it has its supply.
    pub const fn switch_on(&mut self) {
        self.is_off_by_key = false;
    }

    /// Follows its condition `now`, `step_s` after the last time.
    ///
    /// A unit whose supply is good the first time anybody tells of it has been working all
    /// along. Any other comes on with a start, and the step in which it does so does not count
    /// as time of it (assumed).
    pub fn follow(&mut self, now: Condition, step_s: f64, limits: &UnitLimits) {
        self.state = match self.state {
            _ if !now.supply.is_feeding() => UnitState::Silent,
            _ if self.is_off_by_key => UnitState::OffByKey,
            UnitState::Unknown if now.supply == Supply::Unknown => UnitState::Unknown,
            UnitState::Silent | UnitState::OffByKey => {
                self.times_on = self.times_on.wrapping_add(1);
                limits.starting(0.0, now.is_faulty)
            }
            UnitState::Starting { for_s } => limits.starting(later(for_s, step_s), now.is_faulty),
            UnitState::Failed(Cause::NotStarted) => UnitState::Failed(Cause::NotStarted),
            UnitState::Unknown | UnitState::Working | UnitState::Failed(Cause::Fault) => {
                if now.is_faulty {
                    UnitState::Failed(Cause::Fault)
                } else {
                    UnitState::Working
                }
            }
        };
    }
}
