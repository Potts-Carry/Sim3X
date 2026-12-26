//! Coming on and going off.

use crate::times::COUNTDOWN_S;

/// What the unit is doing with its power.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Power {
    /// Nobody has told of its supply yet. It is taken to have been working all along.
    Untold,
    /// It has no supply, or was put out by its knob.
    Off,
    /// The start picture stands.
    Starting {
        /// The time since it came on, seconds.
        for_s: f64,
    },
    /// It works.
    On,
    /// It works, and counts down to switching off.
    Ending {
        /// The time since its knob went past the stop, seconds.
        for_s: f64,
    },
}

impl Power {
    pub(crate) const fn is_working(self) -> bool {
        matches!(self, Self::Untold | Self::On | Self::Ending { .. })
    }

    /// The state `step_s` later, with or without supply, and with the knob past its stop or
    /// not.
    pub(crate) fn later(self, is_fed: bool, is_past_stop: bool, step_s: f64, start_s: f64) -> Self {
        match self {
            _ if !is_fed => Self::Off,
            Self::Off | Self::Starting { .. } if is_past_stop => Self::Off,
            Self::Off => Self::Starting { for_s: 0.0 },
            Self::Starting { for_s } if for_s + step_s < start_s => Self::Starting {
                for_s: for_s + step_s,
            },
            Self::Ending { for_s } if for_s + step_s < COUNTDOWN_S => Self::Ending {
                for_s: for_s + step_s,
            },
            Self::Ending { .. } => Self::Off,
            Self::Untold | Self::Starting { .. } | Self::On => Self::On,
        }
    }

    /// The knob goes past its stop, or back. The countdown can be stopped; that is assumed
    /// (RPW-009).
    pub(crate) const fn turned(self, is_past_stop: bool) -> Self {
        match self {
            Self::Untold | Self::On if is_past_stop => Self::Ending { for_s: 0.0 },
            Self::Ending { .. } if !is_past_stop => Self::On,
            same => same,
        }
    }

    /// The seconds that the countdown shows: a part of one counts as a whole.
    pub(crate) fn seconds_left(self) -> Option<u8> {
        let Self::Ending { for_s } = self else {
            return None;
        };
        let left_s = COUNTDOWN_S - for_s;
        let whole = left_s as u8;
        Some(whole + u8::from(f64::from(whole) < left_s))
    }
}
