//! A simple aircraft in the simulator's terms.

use std::collections::BTreeMap;

/// Knots of airspeed it keeps, indicated and true.
const IAS_KT: f64 = 100.0;
const TAS_KT: f64 = 105.0;
/// East is positive, as nowhere else in the simulator's terms.
const VARIATION_DEG: f64 = -11.0;
/// It flies level with the nose this far up, degrees.
const LEVEL_DEG: f64 = 2.0;
const FEET_PER_S2: f64 = 32.174;
const FEET_PER_NM: f64 = 6_076.12;
/// The travel of its elevator trim up and down, degrees.
const TRIM_DEG: [f64; 2] = [20.0, 15.0];
/// Seconds from the year 1 to noon of a day in 2026.
const NOON_S: f64 = 63_913_492_800.0;

/// A Cessna that answers its controls as the avionics' servos expect of one, over a windless
/// country at sea level's pressure.
#[derive(Debug, Clone)]
pub(crate) struct Aircraft {
    /// The camera it is seen with: 2 in the cockpit, and from 11 on those of the menus.
    pub(crate) camera: f64,
    /// How long the simulation has run, seconds.
    pub(crate) clock_s: f64,
    pub(crate) latitude_deg: f64,
    pub(crate) longitude_deg: f64,
    pub(crate) altitude_ft: f64,
    /// True heading, degrees.
    pub(crate) heading_deg: f64,
    /// Right and nose up are positive here, and only here.
    pub(crate) roll_deg: f64,
    pub(crate) pitch_deg: f64,
    /// Its pressure altitude jumps now and then, as the simulator's own does.
    pub(crate) jumps: bool,
    /// How much less the airspeed indicator shows, with ice in its tube.
    pub(crate) iced_kt: f64,
    /// Rates of roll, pitch and turn, degrees per second.
    rates: [f64; 3],
}

impl Default for Aircraft {
    fn default() -> Self {
        Self {
            camera: 2.0,
            clock_s: 40.0,
            latitude_deg: 39.13,
            longitude_deg: -75.47,
            altitude_ft: 3_000.0,
            heading_deg: 45.0,
            roll_deg: 0.0,
            pitch_deg: LEVEL_DEG,
            jumps: false,
            iced_kt: 0.0,
            rates: [0.0; 3],
        }
    }
}

impl Aircraft {
    /// Full aileron at 100 knots rolls it 60 degrees a second. A little of it is held
    /// against the propeller, and a fifth of the elevator or as much trim holds it level.
    pub(crate) fn fly(&mut self, variables: &BTreeMap<String, f64>, dt_s: f64) {
        let of = |name: &str| variables.get(name).copied().unwrap_or_default();
        let trim_deg = of("ELEVATOR TRIM POSITION");
        let trim = trim_deg
            / if trim_deg < 0.0 {
                TRIM_DEG[1]
            } else {
                TRIM_DEG[0]
            };
        let nose_up = of("ELEVATOR POSITION") + 1.5 * trim - 0.2;
        let roll = 60.0 * (of("AILERON POSITION") + of("AILERON TRIM PCT") - 0.05);
        let pitch = 30.0 * nose_up - 0.4 * (self.pitch_deg - LEVEL_DEG);
        for (rate, (to, lag_s)) in self.rates.iter_mut().zip([(roll, 0.15), (pitch, 0.3)]) {
            *rate += (to - *rate) * (dt_s / lag_s).min(1.0);
        }
        let [roll, pitch, turn] = &mut self.rates;
        let speed = TAS_KT * FEET_PER_NM / 3_600.0;
        *turn = (FEET_PER_S2 * self.roll_deg.to_radians().tan() / speed).to_degrees();
        self.roll_deg += *roll * dt_s;
        self.pitch_deg += *pitch * dt_s;
        self.heading_deg = (self.heading_deg + *turn * dt_s).rem_euclid(360.0);
        self.altitude_ft += self.climb_ft_s() * dt_s;
        let (east, north) = self.heading_deg.to_radians().sin_cos();
        let miles = TAS_KT * dt_s / 3_600.0;
        self.latitude_deg += north * miles / 60.0;
        self.longitude_deg += east * miles / 60.0 / self.latitude_deg.to_radians().cos();
        self.clock_s += dt_s;
    }

    /// How fast it climbs, feet per second.
    pub(crate) fn climb_ft_s(&self) -> f64 {
        let along = TAS_KT * FEET_PER_NM / 3_600.0;
        along * (self.pitch_deg - LEVEL_DEG).to_radians().sin()
    }

    /// Up by twelve feet every other second, and back within half a second.
    fn jump_ft(&self) -> f64 {
        let since_s = self.clock_s.rem_euclid(2.0);
        if self.jumps {
            12.0 * (1.0 - since_s / 0.5).max(0.0)
        } else {
            0.0
        }
    }

    /// The pressure outside, inches of mercury.
    fn pressure_inhg(&self) -> f64 {
        29.921_26 * (1.0 - self.altitude_ft / 145_366.45).powf(1.0 / 0.190_284)
    }

    /// Writes down what the simulator would have of it.
    pub(crate) fn show(&self, variables: &mut BTreeMap<String, f64>) {
        let magnetic_deg = (self.heading_deg - VARIATION_DEG).rem_euclid(360.0);
        let across = FEET_PER_S2 * self.roll_deg.to_radians().sin();
        for (name, value) in [
            ("SIMULATION TIME", self.clock_s),
            ("ABSOLUTE TIME", NOON_S + self.clock_s),
            ("CAMERA STATE", self.camera),
            ("IS SLEW ACTIVE", 0.0),
            ("PLANE PITCH DEGREES", -self.pitch_deg),
            ("PLANE BANK DEGREES", -self.roll_deg),
            ("PLANE HEADING DEGREES MAGNETIC", magnetic_deg),
            ("TURN INDICATOR RATE", self.rates[2]),
            ("ACCELERATION BODY X", across),
            ("G FORCE", 1.0 / self.roll_deg.to_radians().cos()),
            ("AIRSPEED INDICATED", IAS_KT - self.iced_kt),
            ("AIRSPEED TRUE", TAS_KT),
            ("AMBIENT PRESSURE", self.pressure_inhg()),
            ("ATTITUDE INDICATOR PITCH DEGREES", 0.3 - self.pitch_deg),
            ("ATTITUDE INDICATOR BANK DEGREES", 0.4 - self.roll_deg),
            ("HEADING INDICATOR", (magnetic_deg + 1.5).rem_euclid(360.0)),
            ("PRESSURE ALTITUDE", self.altitude_ft + self.jump_ft()),
            ("VERTICAL SPEED", self.climb_ft_s() * 60.0),
            ("AMBIENT TEMPERATURE", 9.0),
            ("GPS POSITION LAT", self.latitude_deg),
            ("GPS POSITION LON", self.longitude_deg),
            ("GPS POSITION ALT", self.altitude_ft),
            ("GPS GROUND SPEED", TAS_KT),
            ("GPS GROUND TRUE TRACK", self.heading_deg),
            ("VELOCITY WORLD Y", self.climb_ft_s()),
            ("SIM ON GROUND", 0.0),
            ("GENERAL ENG RPM:1", 2_300.0),
            ("FUEL LEFT QUANTITY", 18.0),
            ("FUEL RIGHT QUANTITY", 19.5),
            ("ELEVATOR TRIM UP LIMIT", TRIM_DEG[0]),
            ("ELEVATOR TRIM DOWN LIMIT", TRIM_DEG[1]),
        ] {
            variables.insert(name.to_owned(), value);
        }
        for (name, at_first) in [
            ("AILERON POSITION", 0.05),
            ("ELEVATOR POSITION", 0.2),
            ("AILERON TRIM PCT", 0.0),
            ("ELEVATOR TRIM POSITION", 0.0),
            ("AUTOPILOT MASTER", 0.0),
            ("ELECTRICAL BUS VOLTAGE:1", 28.0),
        ] {
            variables.entry(name.to_owned()).or_insert(at_first);
        }
    }
}
