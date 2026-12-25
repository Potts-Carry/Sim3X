//! The autopilot's servos at the simulator's ailerons, elevator and elevator trim.

use sim3x_avionics::sensed::{Sensed, Servos as Report, Yoke};
use sim3x_avionics::suite::afcs::ServoCommands;
use sim3x_servos::{Controls as Moved, Gains, Servos as Law};

use crate::sensing::{trim, trim_limit};
use crate::variables::Record;
use crate::wire::Order;

#[cfg(test)]
mod tests;

/// The list with what the servos move on it.
pub(crate) const LIST: u32 = 4;
/// The variables the servos move, in the order of [`Controls`].
pub(crate) const MOVED: [(&str, &str); 3] = [
    ("AILERON POSITION", "position"),
    ("ELEVATOR POSITION", "position"),
    ("ELEVATOR TRIM POSITION", "degrees"),
];

/// Where the simulator's controls are to stand.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Controls {
    /// The ailerons: 1 rolls to the right.
    pub aileron: f64,
    /// The elevator: 1 is nose up.
    pub elevator: f64,
    /// The elevator trim tab, degrees, nose up positive.
    pub trim_deg: f64,
}

impl Controls {
    /// The order that puts them there.
    pub(crate) fn order(self) -> Order {
        let values = [self.aileron, self.elevator, self.trim_deg];
        Order::set(LIST, &values, "the controls")
    }
}

/// Those for the simulator's light aircraft. Small steps of the elevator, with no autopilot,
/// showed in version 1.9.37 that all of it would pitch its Cessna 1,100 degrees per second
/// faster each second at 115 knots and 2,600 at 134, and that the nose answers 0.05 to 0.07
/// seconds late. With the gains for other simulators the nose swings up to a stall.
const GAINS: Gains = Gains {
    pitch_rate: [0.6, 4.0],
    pitch: [0.004, 0.03],
    most: 0.3,
    trim_between: [0.04, 0.01],
    trim_per_s: 0.004,
    ..Gains::LIGHT_AIRCRAFT
};

/// The pitch and roll servos and the pitch trim motor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Servos(Law);

impl Default for Servos {
    fn default() -> Self {
        Self(Law::new(GAINS))
    }
}

impl Servos {
    /// Moves the controls from where `record` has them, for `dt_s`, as the avionics that read
    /// `sensed` ask, or as the yoke's trim switch does. Gives nothing while neither moves any,
    /// and the pilot has them.
    pub fn drive(
        &mut self,
        record: &Record,
        (asked, yoke): (&ServoCommands, Yoke),
        sensed: &Sensed,
        dt_s: f64,
    ) -> Option<Controls> {
        let is = |name| record.flight.number(name);
        let stand = Moved {
            roll: is("AILERON POSITION")?,
            pitch: is("ELEVATOR POSITION")?,
            trim: trim(record).unwrap_or_default(),
        };
        let moved = self.0.drive(asked, yoke, (sensed, stand), dt_s)?;
        let still = is("ELEVATOR TRIM POSITION").unwrap_or_default();
        let trim_deg = trim_limit(record, moved.trim).map_or(still, |limit| moved.trim * limit);
        Some(Controls {
            aileron: moved.roll,
            elevator: moved.pitch,
            trim_deg,
        })
    }

    /// What the servos tell the avionics.
    #[must_use]
    pub fn report(&self, yoke: Yoke) -> Report {
        self.0.report(yoke)
    }
}
