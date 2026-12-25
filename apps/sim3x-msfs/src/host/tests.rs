//! The host between a stand-in for the simulator and a device whose crew works the panel,
//! over the sockets they really have.

mod broken_off;
mod flown;
mod live;

use std::time::{Duration, Instant};

use sim_glass_link::Station;
use sim3x_avionics::Suite;
use sim3x_avionics::command::Command;
use sim3x_avionics::suite::afcs::AfcsKey;
use sim3x_panel::{CrewAction, PROTOCOL, Received};
use tempfile::TempDir;

use super::*;
use crate::stand_in::{PATIENCE, StandIn};

/// The time between two frames.
const FRAME_S: f64 = 0.04;

/// The simulator, the host and a device, on a clock of their own: a busy computer makes the
/// test slower and nothing else.
struct Together {
    host: Host,
    msfs: StandIn,
    station: Station<Received, CrewAction>,
    now: Instant,
    _folder: TempDir,
}

impl Together {
    fn new() -> Self {
        let msfs = StandIn::start();
        let folder = tempfile::tempdir().unwrap();
        let arguments = Arguments {
            simconnect: msfs.address(),
            panel: "127.0.0.1:0".parse().unwrap(),
            folder: Some(folder.path().join("unit")),
            navdata: vec![folder.path().join("no data")],
            failures: Vec::new(),
        };
        let host = Host::open_blocking(&arguments).unwrap();
        let station = Station::connect_blocking(host.panel_address(), PROTOCOL, PATIENCE).unwrap();
        let mut together = Self {
            host,
            msfs,
            station,
            now: Instant::now(),
            _folder: folder,
        };
        together.connect();
        together
    }

    /// Flies until the autopilot is engaged and moves the controls. The press may come after
    /// the last frame of a second, and then nothing has moved yet.
    fn with_the_autopilot() -> Self {
        let mut together = Self::new();
        together.fly(10.0);
        together.press(Command::Afcs(AfcsKey::Autopilot));
        together.until(5, |suite| suite.afcs.engaged);
        let moved = (0..5).any(|_| together.frame() == Stepped::Moved);
        assert!(moved, "the servos never moved");
        together
    }

    /// Has the host find the simulator, while no time goes by for the avionics.
    fn connect(&mut self) {
        let began = Instant::now();
        while !self.msfs.is_asked() {
            assert!(began.elapsed() < PATIENCE, "the host never called");
            self.host.step_blocking(self.now).unwrap();
            self.msfs.attend();
        }
    }

    /// Lets `seconds` go by in which no frame comes.
    fn wait(&mut self, seconds: f64) {
        let until = self.now + Duration::from_secs_f64(seconds);
        while self.now < until {
            self.now += Duration::from_millis(250);
            assert_eq!(self.host.step_blocking(self.now).unwrap(), Stepped::Alone);
            self.msfs.attend();
        }
    }

    /// Sends nothing until the avionics are `as_wanted`, on the clock on the wall: by it the
    /// host tells a simulator that stands still from one that is gone.
    fn keep_silent_until(&mut self, as_wanted: impl Fn(&Suite) -> bool) {
        let (began, now) = (Instant::now(), self.now);
        while !as_wanted(self.host.suite()) {
            assert!(began.elapsed() < PATIENCE, "nobody was told");
            self.now = now + began.elapsed();
            assert_eq!(self.host.step_blocking(self.now).unwrap(), Stepped::Alone);
            self.msfs.attend();
        }
    }

    /// Has the host take the frame that is on its way.
    fn step(&mut self) -> Stepped {
        self.now += Duration::from_secs_f64(FRAME_S);
        let began = Instant::now();
        while began.elapsed() < PATIENCE {
            let stepped = self.host.step_blocking(self.now).unwrap();
            if stepped != Stepped::Alone {
                return stepped;
            }
        }
        panic!("the frame never came")
    }

    /// One frame of the simulator, after which it has the controls that came of it.
    fn frame(&mut self) -> Stepped {
        self.msfs.fly(FRAME_S);
        let set = self.msfs.set;
        let stepped = self.step();
        let began = Instant::now();
        self.msfs.attend();
        while stepped == Stepped::Moved && self.msfs.set == set {
            assert!(began.elapsed() < PATIENCE, "no controls came");
            self.msfs.attend();
        }
        stepped
    }

    fn fly(&mut self, seconds: f64) {
        for _ in 0..(seconds / FRAME_S).round() as u32 {
            self.frame();
        }
    }

    /// Flies for at most `seconds` until the device shows avionics that are `as_wanted`. The
    /// flight waits for the device every second, or it would be over before that has looked.
    fn until(&mut self, seconds: u32, as_wanted: impl Fn(&Suite) -> bool) -> Box<Suite> {
        for _ in 0..seconds {
            self.fly(1.0);
            let shown = self.shown();
            if as_wanted(&shown) {
                return shown;
            }
        }
        panic!(
            "the device never showed that: {:#?}",
            self.host.suite().afcs
        )
    }

    /// What the device shows once it shows the avionics as they are.
    fn shown(&mut self) -> Box<Suite> {
        let began = Instant::now();
        while began.elapsed() < PATIENCE {
            self.host.step_blocking(self.now).unwrap();
            let shown = self.station.latest_blocking(Duration::from_millis(40));
            if let Some(shown) = shown.filter(|shown| *shown.suite == *self.host.suite()) {
                return shown.suite;
            }
        }
        panic!(
            "the device never showed the avionics as they are: {:?}",
            self.station.ended()
        )
    }

    fn press(&self, command: Command) {
        self.station.send(&CrewAction::Command(command)).unwrap();
    }

    /// A variable of the simulator.
    fn is(&self, name: &str) -> f64 {
        self.msfs.variables[name]
    }

    /// Takes orders until the `wanted` has been done.
    fn attend_until(&mut self, wanted: impl Fn(&StandIn) -> bool) {
        let began = Instant::now();
        while !wanted(&self.msfs) {
            assert!(began.elapsed() < PATIENCE, "it was not done");
            self.msfs.attend();
        }
    }
}
