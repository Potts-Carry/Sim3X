//! The host beside a stand-in for X-Plane, over the sockets they really have.

mod broken_off;
mod flown;

use std::time::{Duration, Instant};

use sim_glass_link::Station;
use sim3x_avionics::Suite;
use sim3x_avionics::command::{Command, RadioCommand, Select, TunerId};
use sim3x_avionics::earth::wrap_180;
use sim3x_avionics::sensed::Yoke;
use sim3x_avionics::suite::afcs::{AfcsKey, Vertical};
use sim3x_panel::{CrewAction, PROTOCOL, Received};
use tempfile::TempDir;

use super::*;
use crate::stand_in::{OVERRIDE, PITCH, ROLL, StandIn, TRIM};

/// The time between two frames of X-Plane.
const FRAME_S: f64 = 0.04;
/// Longer than anything takes, even on a busy computer.
const PATIENCE: Duration = Duration::from_secs(20);
/// The servos test themselves for a while after the power comes on.
const TEST_S: f64 = 11.0;

/// X-Plane, the host and a crew at a device, on a clock of their own: a busy computer makes
/// the test slower and nothing else.
struct Together {
    host: Option<Host>,
    xplane: StandIn,
    station: Station<Received, CrewAction>,
    now: Instant,
    arguments: Arguments,
    _folder: TempDir,
}

impl Together {
    /// X-Plane runs, and the host has just been started.
    fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let xplane = StandIn::start();
        let any = "127.0.0.1:0".parse().unwrap();
        let arguments = Arguments {
            xplane: xplane.address(),
            panel: any,
            folder: Some(folder.path().join("unit")),
            navdata: vec![folder.path().join("no data")],
            failures: Vec::new(),
        };
        let (host, station) = opened(&arguments);
        Self {
            host: Some(host),
            xplane,
            station,
            now: Instant::now(),
            arguments,
            _folder: folder,
        }
    }

    /// The same after the servos' test, with the autopilot holding heading and altitude.
    fn engaged() -> Self {
        let mut together = Self::new();
        together.listen();
        together.fly(TEST_S);
        for command in [
            Command::Select(Select::HeadingToCurrent),
            Command::Afcs(AfcsKey::Autopilot),
            Command::Afcs(AfcsKey::Heading),
            Command::Afcs(AfcsKey::Altitude),
        ] {
            together.press(command);
        }
        together.until(5, |suite| suite.afcs.vertical == Vertical::Altitude);
        together.fly(1.0);
        assert_eq!(together.xplane.get(OVERRIDE), 1.0);
        together
    }

    /// Starts the host again.
    fn start_host(&mut self) {
        let (host, station) = opened(&self.arguments);
        self.host = Some(host);
        self.station = station;
    }

    fn host(&mut self) -> &mut Host {
        self.host.as_mut().unwrap()
    }

    fn suite(&mut self) -> &Suite {
        self.host().suite()
    }

    /// One turn of the host's loop, with X-Plane's clock where it is, which takes what came.
    fn turn(&mut self) -> Stepped {
        self.xplane.send();
        let now = self.now;
        let stepped = self.host().step_blocking(now).unwrap();
        self.xplane.take();
        stepped
    }

    /// One turn while nothing comes from X-Plane, which takes what came.
    fn turn_alone(&mut self) {
        let now = self.now;
        assert_eq!(self.host().step_blocking(now).unwrap(), Stepped::Alone);
        self.xplane.take();
    }

    /// Turns until the avionics hear X-Plane.
    fn listen(&mut self) {
        let began = Instant::now();
        while began.elapsed() < PATIENCE {
            if self.turn() != Stepped::Alone {
                return;
            }
            self.now += Duration::from_millis(100);
        }
        panic!("X-Plane was never heard")
    }

    /// Flies, a frame at a time, each of which the host takes.
    fn fly(&mut self, seconds: f64) {
        for _ in 0..(seconds / FRAME_S).round() as u32 {
            self.xplane.fly(FRAME_S);
            self.now += Duration::from_secs_f64(FRAME_S);
            self.xplane.send();
            let began = Instant::now();
            let now = self.now;
            while self.host().step_blocking(now).unwrap() == Stepped::Alone {
                assert!(began.elapsed() < PATIENCE, "the record never came");
            }
            self.xplane.take();
        }
    }

    /// Flies for at most `seconds` until the avionics are `as_wanted`. Keys may come late on a
    /// busy computer, and so every second waits for them a little.
    fn until(&mut self, seconds: u32, as_wanted: impl Fn(&Suite) -> bool) {
        for _ in 0..seconds {
            self.fly(1.0);
            if as_wanted(self.suite()) {
                return;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        panic!("that never was: {:#?}", self.suite().afcs)
    }

    fn press(&self, command: Command) {
        self.station.send(&CrewAction::Command(command)).unwrap();
    }

    /// Holds the disconnect button on the yoke, until the frame after the autopilot is off.
    /// X-Plane tells of the servos one frame longer.
    fn disconnect(&mut self) {
        let held = Yoke {
            disconnect: true,
            trim: 0,
        };
        self.station.send(&CrewAction::Hold(held)).unwrap();
        let began = Instant::now();
        while self.suite().afcs.engaged {
            assert!(began.elapsed() < PATIENCE, "the button never worked");
            self.fly(FRAME_S);
        }
    }

    /// X-Plane's servos: whether they are let, and what they hold.
    fn servos(&self) -> [f32; 3] {
        [OVERRIDE, ROLL, PITCH].map(|path| self.xplane.get(path))
    }
}

fn opened(arguments: &Arguments) -> (Host, Station<Received, CrewAction>) {
    let host = Host::open_blocking(arguments).unwrap();
    let station = Station::connect_blocking(host.panel_address(), PROTOCOL, PATIENCE).unwrap();
    (host, station)
}
