//! What is told of a supply.

/// What a host tells of a supply in one moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SupplyInput {
    /// The host does not know of this supply, or only that it is on: the unit has power.
    NotTold,
    /// The host knows of it, but has no reading now.
    NoReading,
    /// It has so many volts. A host that knows only on and off gives zero for off. A number
    /// that is not finite is no reading.
    Volts(f64),
}
