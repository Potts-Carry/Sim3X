//! Whether the aircraft flies.

use sim3x_lines::GroundSpeed;

/// Where the aircraft is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Place {
    /// It stands or rolls on the ground.
    Ground,
    /// It flies.
    Air,
}

/// What tells flight from standing on the ground, beside the speed the navigator reports. A
/// number that is not finite is a missing one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FlightSigns {
    /// What another unit has found.
    pub reported: Option<Place>,
    /// What the contact at the landing gear says.
    pub gear: Option<Place>,
    /// The airspeed, knots.
    pub airspeed_kt: Option<f64>,
    /// The height above the ground, from a position and a map of the terrain, feet.
    pub above_ground_ft: Option<f64>,
    /// The height above the ground as a radio altimeter measures it, feet.
    pub radio_altitude_ft: Option<f64>,
}

impl FlightSigns {
    /// Nothing is known.
    pub const NONE: Self = Self {
        reported: None,
        gear: None,
        airspeed_kt: None,
        above_ground_ft: None,
        radio_altitude_ft: None,
    };

    /// Where the aircraft is by all that is known, and nothing if nothing is.
    ///
    /// XMD-020 lists the sources and not how they are weighed. Assumed: what somebody has found
    /// or a contact says goes before what has to be judged by a number, and of the numbers one
    /// that speaks for flight is enough. The track is listed too, but nothing says what for.
    pub(crate) fn place(
        &self,
        ground_speed: Option<GroundSpeed>,
        limits: &FlightLimits,
    ) -> Option<Place> {
        self.reported
            .or(self.gear)
            .or_else(|| self.measured(ground_speed, limits))
    }

    fn measured(&self, ground_speed: Option<GroundSpeed>, limits: &FlightLimits) -> Option<Place> {
        [
            (ground_speed.map(GroundSpeed::get), limits.ground_speed_kt),
            (self.airspeed_kt, limits.airspeed_kt),
            (self.above_ground_ft, limits.height_ft),
            (self.radio_altitude_ft, limits.height_ft),
        ]
        .into_iter()
        .filter_map(|(value, limit)| Some(value.filter(|value| value.is_finite())? >= limit))
        .reduce(|flies, also| flies || also)
        .map(|flies| if flies { Place::Air } else { Place::Ground })
    }
}

/// From when on a number speaks for flight. They belong to the kind of aircraft.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FlightLimits {
    /// The speed over the ground, knots.
    pub ground_speed_kt: f64,
    /// The airspeed, knots.
    pub airspeed_kt: f64,
    /// The height above the ground, feet.
    pub height_ft: f64,
}

/// Those of a light aeroplane. All are assumed: XMD-020 has no numbers.
impl Default for FlightLimits {
    fn default() -> Self {
        Self {
            ground_speed_kt: 50.0,
            airspeed_kt: 50.0,
            height_ft: 50.0,
        }
    }
}
