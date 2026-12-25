//! What the navigator tells the transponder.

use crate::{Accuracy, Direction, GroundSpeed, Height, Latitude, Longitude, Seconds};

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
    /// The estimated horizontal error.
    pub accuracy: Option<Accuracy>,
    /// Coordinated universal time since the beginning of 1970, once the receiver knows it.
    pub utc: Option<Seconds>,
}
