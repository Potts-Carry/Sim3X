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

    fn yoke(record: &Record) -> Yoke {
        record.yoke()
    }

    fn goes_around(record: &Record) -> bool {
        record.goes_around()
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
        // X-Plane moves the trim itself by the switch in its aircraft. The servos move it
        // by the one at the panels alone, or it would run at twice its speed.
        let yoke = match Self::yoke(record).trim {
            0 => yoke,
            _ => Yoke { trim: 0, ..yoke },
        };
        self.servos.drive(asked, yoke, (sensed, record), dt_s)
    }
}
