//! What the unit keeps while it has no power.

use crate::database::{DATABASES, Databases};
use crate::fuel::{Fuel, FuelUnit};

/// All that is kept.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Memory {
    /// The databases inside the unit.
    pub databases: Databases,
    /// The fuel.
    pub fuel: Fuel,
    /// The unit in which it is shown.
    pub fuel_unit: FuelUnit,
}

impl Memory {
    /// What a unit has that was never worked.
    pub fn new() -> Self {
        Self {
            databases: [None; DATABASES],
            fuel: Fuel::default(),
            fuel_unit: FuelUnit::default(),
        }
    }
}

impl Default for Memory {
    fn default() -> Self {
        Self::new()
    }
}
