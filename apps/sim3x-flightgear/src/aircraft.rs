//! The sensors and the servos of the aircraft that FlightGear flies.

#[cfg(test)]
mod tests;

use sim3x_avionics::earth::LatLon;
use sim3x_avionics::sensed::{Sensed, Yoke};
use sim3x_avionics::suite::afcs::ServoCommands;
use sim3x_beside::Equipment;
use sim3x_flightgear::{Controls, Moved, Record, Sensing, Servos, yoke};

/// What the avionics have of it, by FlightGear's records.
#[derive(Debug, Default)]
pub struct Aircraft {
    sensing: Sensing,
    servos: Servos,
}

impl Equipment for Aircraft {
    type Record = Record;
    type Controls = Moved;

    fn clock_s(record: &Record) -> Option<f64> {
        record.clock_s()
    }

    fn at(record: &Record) -> Option<LatLon> {
        record.at()
    }

    fn yoke(record: &Record) -> Yoke {
        yoke(record)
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
    ) -> Option<Moved> {
        let controls = Controls::of(record);
        self.servos.drive(asked, yoke, (sensed, controls), dt_s)
    }

    fn rest(&mut self) {
        self.sensing = Sensing::default();
        self.servos.rest();
    }

    fn let_go(&mut self) -> Option<Moved> {
        self.servos.let_go()
    }
}
