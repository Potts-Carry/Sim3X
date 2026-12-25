//! The sensors and the servos of the aircraft that X-Plane flies.

#[cfg(test)]
mod tests;

use sim3x_avionics::earth::LatLon;
use sim3x_avionics::sensed::{Sensed, Yoke};
use sim3x_avionics::suite::afcs::ServoCommands;
use sim3x_beside::Equipment;
use sim3x_xplane::{Controls, Record, Sensing, Servos};

/// What the avionics have of it, by X-Plane's records.
#[derive(Debug, Default)]
pub struct Aircraft {
    sensing: Sensing,
    servos: Servos,
}

impl Equipment for Aircraft {
    type Record = Record;
    type Controls = Controls;

    fn clock_s(record: &Record) -> Option<f64> {
        record.clock_s()
    }

    fn at(record: &Record) -> Option<LatLon> {
        record.at()
    }

    /// X-Plane has no dataref for the buttons: they are pressed at the panel.
    fn yoke(_: &Record) -> Yoke {
        Yoke::default()
    }

    fn sense(&mut self, record: &Record, yoke: Yoke, uptime_s: f64, dt_s: f64) -> Sensed {
        let report = self.servos.report(yoke);
        self.sensing.sense(record, report, uptime_s, dt_s)
    }

    fn drive(
        &mut self,
        record: &Record,
        asked: &ServoCommands,
        yoke: Yoke,
        sensed: &Sensed,
        dt_s: f64,
    ) -> Option<Controls> {
        self.servos.drive(asked, yoke, (sensed, record), dt_s)
    }
}
