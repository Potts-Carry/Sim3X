//! The sensors and the servos of the aircraft that the simulator flies.

use sim3x_avionics::earth::LatLon;
use sim3x_avionics::sensed::{Sensed, Yoke};
use sim3x_avionics::suite::afcs::ServoCommands;
use sim3x_beside::Equipment;
use sim3x_msfs::{Moved, Record, Servos, sense};

/// What the avionics have of it, by the simulator's frames.
#[derive(Debug, Default)]
pub struct Aircraft {
    servos: Servos,
}

impl Equipment for Aircraft {
    type Record = Box<Record>;
    type Controls = Moved;

    fn clock_s(record: &Box<Record>) -> Option<f64> {
        record.clock_s()
    }

    fn at(record: &Box<Record>) -> Option<LatLon> {
        record.at()
    }

    fn yoke(record: &Box<Record>) -> Yoke {
        record.yoke()
    }

    fn disconnects(record: &Box<Record>) -> bool {
        record.disconnects()
    }

    fn goes_around(record: &Box<Record>) -> bool {
        record.goes_around()
    }

    fn has_rival(record: &Box<Record>) -> bool {
        record.has_rival()
    }

    fn sense(&mut self, record: &Box<Record>, yoke: Yoke, uptime_s: f64, _: f64) -> Sensed {
        sense(record, self.servos.report(yoke), uptime_s)
    }

    fn drive(
        &mut self,
        record: &Box<Record>,
        asked: &ServoCommands,
        yoke: Yoke,
        sensed: &Sensed,
        dt_s: f64,
    ) -> Option<Moved> {
        // The simulator moves the trim itself by the switch in its aircraft. The servos move it
        // by the one at the panels alone, or it would run at twice its speed. While protection
        // pushes at the trims they keep them, and both switches are theirs.
        let yoke = match Self::yoke(record).trim {
            0 => yoke,
            _ if self.servos.has_trims() => yoke,
            _ => Yoke { trim: 0, ..yoke },
        };
        self.servos.drive(record, (asked, yoke), sensed, dt_s)
    }

    fn rest(&mut self) {
        self.servos.rest();
    }
}
