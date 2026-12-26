//! What an installer sets, and what the maker has written into the unit.

use crate::fuel::FuelDensity;

/// Units that can be connected at most.
pub const CONNECTED: usize = 8;

/// The setup of the unit. It is part of the unit and outlasts its supply.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Setup {
    /// What the maker has written into it.
    pub product: Product,
    /// A heading is wired to it.
    pub has_heading: bool,
    /// A pressure altitude is wired to it.
    pub has_pressure_altitude: bool,
    /// The names of the units that are connected.
    pub connected: [Option<&'static str>; CONNECTED],
    /// The weight of the fuel.
    pub fuel_density: FuelDensity,
}

/// The setup as it is taken where nobody knows it: that heading and altitude come over the
/// display is assumed.
impl Default for Setup {
    fn default() -> Self {
        Self {
            product: Product::default(),
            has_heading: true,
            has_pressure_altitude: true,
            connected: [None; CONNECTED],
            fuel_density: FuelDensity::GASOLINE,
        }
    }
}

/// What the maker has written into the unit. Whoever installs it fills this in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Product {
    /// Its name in the start picture.
    pub name: &'static str,
    /// The short name by which its messages call it.
    pub short_name: &'static str,
    /// The line of the copyright.
    pub copyright: &'static str,
    /// The version of its software.
    pub software: &'static str,
    /// The version of the software of its receiver for satellites.
    pub receiver_software: &'static str,
    /// Its serial number.
    pub serial: &'static str,
    /// The identification of the system.
    pub system: &'static str,
    /// The names of its other parts, each with the version of its software.
    pub parts: &'static [(&'static str, &'static str)],
}
