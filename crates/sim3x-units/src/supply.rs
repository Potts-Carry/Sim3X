//! The supply of a unit.

#[cfg(test)]
mod tests;

use sim3x_lines::SupplyInput;

use crate::elapsed::{is_within, later};

/// The limits of a supply.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SupplyLimits {
    /// The unit works with this and more, volts.
    pub least_volts: f64,
    /// The unit lives through a gap that is shorter than this, seconds.
    pub rides_through_s: f64,
}

/// The supply of a unit.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Supply {
    /// Nobody has told of it yet. The unit is taken to be fed.
    #[default]
    Unknown,
    /// It gave enough last time.
    On,
    /// It gives too little, and the unit lives on what it has stored.
    Low {
        /// The time since the step that found it low, seconds.
        for_s: f64,
    },
    /// The unit has no power.
    Off,
}

/// What an input comes to.
enum Given {
    Enough,
    TooLittle,
    Nothing,
}

impl Supply {
    /// Whether the unit has power.
    pub const fn is_feeding(self) -> bool {
        !matches!(self, Self::Off)
    }

    /// Follows the supply, of which `input` is told now, `step_s` after the last time.
    ///
    /// Without a reading, and a number that is not finite is none (assumed), it stays as it is,
    /// but a gap goes on being counted, from the step that found it low (assumed). A supply that is
    /// too low the first time it is told of is off at once: the unit was never on.
    pub fn follow(&mut self, input: SupplyInput, step_s: f64, limits: &SupplyLimits) {
        *self = match (*self, limits.judge(input)) {
            (_, Given::Enough) => Self::On,
            (Self::Low { for_s }, _) => {
                let for_s = later(for_s, step_s);
                if is_within(for_s, limits.rides_through_s) {
                    Self::Low { for_s }
                } else {
                    Self::Off
                }
            }
            (same, Given::Nothing) => same,
            (Self::On, Given::TooLittle) => Self::Low { for_s: 0.0 },
            (Self::Unknown | Self::Off, Given::TooLittle) => Self::Off,
        };
    }
}

impl SupplyLimits {
    fn judge(&self, input: SupplyInput) -> Given {
        match input {
            SupplyInput::NotTold => Given::Enough,
            SupplyInput::Volts(volts) if volts.is_finite() => {
                if self.least_volts.is_finite() && volts >= self.least_volts {
                    Given::Enough
                } else {
                    Given::TooLittle
                }
            }
            SupplyInput::NoReading | SupplyInput::Volts(_) => Given::Nothing,
        }
    }
}
