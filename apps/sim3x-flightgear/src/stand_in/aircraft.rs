//! A simple aircraft in FlightGear's terms.

use super::Tree;

/// Knots of airspeed it keeps, indicated and true.
const IAS_KT: f64 = 100.0;
const TAS_KT: f64 = 105.0;
const VARIATION_DEG: f64 = -11.0;
/// It flies level with the nose this far up, degrees.
const LEVEL_DEG: f64 = 2.0;
const FEET_PER_S2: f64 = 32.174;
const FEET_PER_NM: f64 = 6_076.12;

/// A Cessna that answers its controls as the avionics' servos expect of one, over a windless
/// country at sea level's pressure.
#[derive(Debug, Clone)]
pub(crate) struct Aircraft {
    /// How long the simulation has run, seconds.
    pub(crate) clock_s: f64,
    /// The day it flies on.
    pub(crate) day: &'static str,
    pub(crate) latitude_deg: f64,
    pub(crate) longitude_deg: f64,
    pub(crate) altitude_ft: f64,
    /// True heading, degrees.
    pub(crate) heading_deg: f64,
    pub(crate) roll_deg: f64,
    pub(crate) pitch_deg: f64,
    pub(crate) on_ground: bool,
    /// Rates of roll, pitch and turn, degrees per second.
    rates: [f64; 3],
}

impl Default for Aircraft {
    fn default() -> Self {
        Self {
            clock_s: 40.0,
            day: "2026-05-04",
            latitude_deg: 39.13,
            longitude_deg: -75.47,
            altitude_ft: 3_000.0,
            heading_deg: 45.0,
            roll_deg: 0.0,
            pitch_deg: LEVEL_DEG,
            on_ground: false,
            rates: [0.0; 3],
        }
    }
}

impl Aircraft {
    /// The properties of FlightGear with this aircraft in it.
    pub(crate) fn tree(&self) -> Tree {
        let mut tree = Tree::default();
        self.show(&mut tree);
        tree
    }

    /// Full aileron at 100 knots rolls it 60 degrees a second. A little of it is held
    /// against the propeller, and a fifth of the elevator or as much trim holds it level.
    pub(crate) fn fly(&mut self, tree: &Tree, dt_s: f64) {
        let control = |name: &str| {
            let node = format!("/controls/flight/{name}");
            tree.number(&node).unwrap_or_default().clamp(-1.0, 1.0)
        };
        let nose_up = -(control("elevator") + 1.5 * control("elevator-trim")) - 0.2;
        let roll = 60.0 * (control("aileron") + control("aileron-trim") - 0.05);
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

    fn climb_ft_s(&self) -> f64 {
        let along = TAS_KT * FEET_PER_NM / 3_600.0;
        along * (self.pitch_deg - LEVEL_DEG).to_radians().sin()
    }

    /// Writes down what FlightGear would have of it.
    pub(crate) fn show(&self, tree: &mut Tree) {
        let seconds = self.clock_s as u32;
        let clock = [seconds / 3_600 % 24, seconds / 60 % 60, seconds % 60];
        let [hour, minute, second] = clock.map(|part| format!("{part:02}"));
        tree.set(
            "/sim/time/gmt",
            format!("{}T{hour}:{minute}:{second}", self.day),
        );
        for (node, value) in [
            ("/sim/time/elapsed-sec", self.clock_s),
            ("/orientation/pitch-deg", self.pitch_deg),
            ("/orientation/roll-deg", self.roll_deg),
            (
                "/orientation/heading-magnetic-deg",
                (self.heading_deg - VARIATION_DEG).rem_euclid(360.0),
            ),
            ("/orientation/yaw-rate-degps", self.rates[2]),
            ("/orientation/track-deg", self.heading_deg),
            ("/accelerations/pilot/y-accel-fps_sec", 0.0),
            (
                "/accelerations/pilot/z-accel-fps_sec",
                -FEET_PER_S2 / self.roll_deg.to_radians().cos(),
            ),
            (
                "/instrumentation/airspeed-indicator/indicated-speed-kt",
                IAS_KT,
            ),
            (
                "/instrumentation/altimeter/pressure-alt-ft",
                self.altitude_ft,
            ),
            ("/environment/temperature-degc", 9.0),
            ("/environment/magnetic-variation-deg", VARIATION_DEG),
            ("/position/latitude-deg", self.latitude_deg),
            ("/position/longitude-deg", self.longitude_deg),
            ("/position/altitude-ft", self.altitude_ft),
            ("/velocities/groundspeed-kt", TAS_KT),
            ("/velocities/vertical-speed-fps", self.climb_ft_s()),
            ("/surface-positions/flap-pos-norm", 0.0),
            ("/engines/engine[0]/rpm", 2_300.0),
            ("/consumables/fuel/tank[0]/level-gal_us", 18.0),
            ("/consumables/fuel/tank[1]/level-gal_us", 19.5),
        ] {
            // FlightGear writes ten digits of a number.
            let digits: f64 = format!("{value:.9e}").parse().unwrap();
            tree.set(node, digits);
        }
        tree.set("/gear/gear[0]/wow", self.on_ground);
        for (node, at_first) in [
            ("/controls/flight/aileron", 0.05),
            ("/controls/flight/elevator", -0.2),
            ("/controls/flight/aileron-trim", 0.0),
            ("/controls/flight/elevator-trim", 0.0),
        ] {
            let now = tree.number(node).unwrap_or(at_first);
            tree.set(node, now);
        }
    }
}
