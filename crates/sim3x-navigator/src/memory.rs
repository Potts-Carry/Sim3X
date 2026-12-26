//! What the unit keeps while it has no power.

use crate::database::{DATABASES, Databases};
use crate::fuel::Fuel;
use crate::settings::Settings;

/// All that is kept.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Memory {
    /// The databases inside the unit.
    pub databases: Databases,
    /// The fuel.
    pub fuel: Fuel,
    /// What is set on the System pages.
    pub settings: Settings,
}

impl Memory {
    /// What a unit has that was never worked.
    pub fn new() -> Self {
        Self {
            databases: [None; DATABASES],
            fuel: Fuel::default(),
            settings: Settings::default(),
        }
    }
}

impl Default for Memory {
    fn default() -> Self {
        Self::new()
    }
}
