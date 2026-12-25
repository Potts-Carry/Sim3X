//! The sensors and the servos of the aircraft that the simulator flies.

use sim3x_avionics::earth::LatLon;
use sim3x_avionics::sensed::{Sensed, Yoke};
use sim3x_avionics::suite::afcs::ServoCommands;
use sim3x_beside::Equipment;
use sim3x_msfs::{Controls, Record, Sensing, Servos};

/// What the avionics have of it, by the simulator's frames.
#[derive(Debug, Default)]
pub struct Aircraft {
    sensing: Sensing,
    servos: Servos,
}

impl Equipment for Aircraft {
    type Record = Box<Record>;
    type Controls = Controls;

    fn clock_s(record: &Box<Record>) -> Option<f64> {
        record.clock_s()
    }

    fn at(record: &Box<Record>) -> Option<LatLon> {
        record.at()
    }

    /// The simulator has no variables for the buttons on the yoke: those of the panel are
    /// used.
    fn yoke(_: &Box<Record>) -> Yoke {
        Yoke::default()
    }

    fn sense(&mut self, record: &Box<Record>, yoke: Yoke, uptime_s: f64, dt_s: f64) -> Sensed {
        let report = self.servos.report(yoke);
        self.sensing.sense(record, report, uptime_s, dt_s)
    }

    fn drive(
        &mut self,
        record: &Box<Record>,
        asked: &ServoCommands,
        yoke: Yoke,
        sensed: &Sensed,
        dt_s: f64,
    ) -> Option<Controls> {
        self.servos.drive(record, (asked, yoke), sensed, dt_s)
    }
}
