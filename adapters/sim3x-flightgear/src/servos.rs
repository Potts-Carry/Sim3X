//! The autopilot's servos at FlightGear's ailerons, elevator and elevator trim.

use sim3x_avionics::sensed::{Sensed, Servos as Report, Yoke};
use sim3x_avionics::suite::afcs::ServoCommands;
use sim3x_servos::{Controls as Moved, Gains, Servos as Law};

use crate::protocol::{Record, line};

/// Where FlightGear's controls are to stand: 1 is the right aileron up, the elevator down
/// and the trim nose down.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Controls {
    /// The ailerons.
    pub aileron: f64,
    /// The elevator.
    pub elevator: f64,
    /// The elevator trim.
    pub trim: f64,
}

impl Controls {
    /// The controls as `record` has them.
    #[must_use]
    pub fn of(record: &Record) -> Self {
        let at = |name: &str| {
            let path = format!("/controls/flight/{name}");
            record.number(&path).unwrap_or_default()
        };
        Self {
            aileron: at("aileron"),
            elevator: at("elevator"),
            trim: at("elevator-trim"),
        }
    }

    /// The line that puts them there.
    #[must_use]
    pub fn line(self) -> String {
        line(&[self.aileron, self.elevator, self.trim])
    }
}

/// The pitch and roll servos and the pitch trim motor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Servos(Law);

impl Default for Servos {
    fn default() -> Self {
        Self(Law::new(Gains::LIGHT_AIRCRAFT))
    }
}

impl Servos {
    /// Moves the `controls` for `dt_s` as the avionics that read `sensed` ask, or as the
    /// yoke's trim switch does. While neither moves any there is nothing to send, and the
    /// pilot has them. The yoke's disconnect button takes the power from the servos and the
    /// trim motor for as long as it is held, whatever is asked, and the switch is dead while
    /// the autopilot has failed.
    pub fn drive(
        &mut self,
        asked: &ServoCommands,
        yoke: Yoke,
        (sensed, controls): (&Sensed, Controls),
        dt_s: f64,
    ) -> Option<Controls> {
        let stand = Moved {
            roll: controls.aileron,
            pitch: -controls.elevator,
            trim: -controls.trim,
        };
        let moved = self.0.drive(asked, yoke, (sensed, stand), dt_s)?;
        Some(Controls {
            aileron: moved.roll,
            elevator: -moved.pitch,
            trim: -moved.trim,
        })
    }

    /// What the servos tell the avionics.
    #[must_use]
    pub fn report(&self, yoke: Yoke) -> Report {
        self.0.report(yoke)
    }
}
