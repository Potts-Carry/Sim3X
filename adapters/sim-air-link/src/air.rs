//! What is asked for, and what is told of it.

/// Layers of wind that can be told of.
pub const WINDS: usize = 13;
/// Layers of clouds that can be told of.
pub const CLOUDS: usize = 3;

/// The pressures at sea level that there can be, pascals: a little more than were ever measured.
const SEA_LEVEL_PA: [f32; 2] = [85_000.0, 110_000.0];
/// And the temperatures near the ground and aloft, Celsius.
const CELSIUS: [f32; 2] = [-120.0, 70.0];
/// No wind is stronger, metres a second.
const STRONGEST_M_S: f32 = 200.0;

/// A point of the simulated world.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Point {
    /// Latitude, degrees north.
    pub latitude_deg: f64,
    /// Longitude, degrees east.
    pub longitude_deg: f64,
    /// Height above the sea, metres.
    pub altitude_m: f64,
}

impl Point {
    /// Whether there is such a point.
    #[must_use]
    pub fn is_sound(&self) -> bool {
        self.latitude_deg.abs() <= 90.0
            && self.longitude_deg.abs() <= 180.0
            && (-1_000.0..=100_000.0).contains(&self.altitude_m)
    }
}

/// The wind at one height.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Wind {
    /// The height above the sea, metres.
    pub altitude_m: f32,
    /// Where it comes from, true degrees.
    pub from_deg: f32,
    /// Its speed, metres a second.
    pub speed_m_s: f32,
    /// Its speed in the gusts, metres a second.
    pub gust_m_s: f32,
    /// How rough the air is, on the scale of the simulator.
    pub turbulence: f32,
}

/// One layer of clouds.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Cloud {
    /// Their kind, by the numbers of the simulator.
    pub kind: f32,
    /// How much of the sky they cover, zero to one.
    pub cover: f32,
    /// Where they begin, metres above the sea.
    pub base_m: f32,
    /// Where they end, metres above the sea.
    pub top_m: f32,
}

/// The air at a point.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Air {
    /// The simulator has a report of its own for the place, and did not only reckon.
    pub is_reported: bool,
    /// Temperature at the point, Celsius.
    pub temperature_c: f32,
    /// Dew point there, Celsius.
    pub dewpoint_c: f32,
    /// Pressure there, pascals.
    pub pressure_pa: f32,
    /// Pressure at sea level, pascals.
    pub sea_level_pa: f32,
    /// Visibility at the ground, metres.
    pub visibility_m: f32,
    /// Precipitation at the point, on the scale of the simulator.
    pub precipitation: f32,
    /// Precipitation at the ground, on the scale of the simulator.
    pub precipitation_at_ground: f32,
    /// Where the wind at the point comes from, true degrees.
    pub wind_from_deg: f32,
    /// Its speed, metres a second.
    pub wind_m_s: f32,
    /// How rough the air is there, on the scale of the simulator.
    pub turbulence: f32,
    /// The winds at other heights, as far as they are known.
    pub winds: [Option<Wind>; WINDS],
    /// The clouds, as far as there are any.
    pub clouds: [Option<Cloud>; CLOUDS],
}

impl Air {
    /// Whether there can be such air. A simulator that knows nothing of a place may tell of
    /// zeros, or of anything.
    #[must_use]
    pub fn is_sound(&self) -> bool {
        let within = |[low, high]: [f32; 2], value: f32| (low..=high).contains(&value);
        within(SEA_LEVEL_PA, self.sea_level_pa)
            && within(CELSIUS, self.temperature_c)
            && within(CELSIUS, self.dewpoint_c)
            && within([0.0, STRONGEST_M_S], self.wind_m_s)
            && within([-360.0, 360.0], self.wind_from_deg)
            && within([0.0, 1.0e6], self.visibility_m)
            && [
                self.pressure_pa,
                self.precipitation,
                self.precipitation_at_ground,
                self.turbulence,
            ]
            .iter()
            .all(|value| value.is_finite())
    }
}
