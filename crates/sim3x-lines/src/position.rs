//! What the navigator tells the transponder.

use crate::{Accuracy, Direction, GroundSpeed, Height, Latitude, Longitude, Seconds};

/// How a receiver has come to its position.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PositionKind {
    /// In three dimensions, from the satellites alone.
    Unaugmented,
    /// In three dimensions, with corrections.
    Differential,
}

/// Where the aircraft is, as the navigator's receiver has it. Without a position there is no
/// report.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PositionReport {
    /// The latitude.
    pub latitude: Latitude,
    /// The longitude.
    pub longitude: Longitude,
    /// The height above mean sea level.
    pub height: Option<Height>,
    /// The speed over the ground.
    pub ground_speed: Option<GroundSpeed>,
    /// The true track over the ground.
    pub track: Option<Direction>,
    /// What kind of position it is, if the receiver says so.
    pub kind: Option<PositionKind>,
    /// The estimated horizontal error.
    pub accuracy: Option<Accuracy>,
    /// Coordinated universal time since the beginning of 1970, once the receiver knows it.
    pub utc: Option<Seconds>,
}
