//! The host between a stand-in for FlightGear and a device whose crew works the panel, over
//! the sockets they really have.

mod broken_off;
mod dated;
mod flown;
mod pushed;
mod unpowered;
mod updated;

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};

use sim_glass_link::Station;
use sim3x_avionics::Suite;
use sim3x_avionics::command::{Command, RadioCommand};
use sim3x_avionics::sensed::failures::PlannedFailure;
use sim3x_avionics::suite::updates::DatabaseSlot;
use sim3x_beside::Terrain;
use sim3x_panel::{CrewAction, PROTOCOL, Received};
use tempfile::TempDir;

use super::*;
use crate::stand_in::{Inputs, PATIENCE, StandIn};
use crate::{command_line, install_blocking};

/// The time between two records.
const FRAME_S: f64 = 0.04;

/// FlightGear, the host and a device, on a clock of their own: a busy computer makes the
/// test slower and nothing else.
struct Together {
    host: Host,
    flightgear: StandIn,
    station: Station<Received, CrewAction>,
    now: Instant,
    /// Frames in which the host moved the controls.
    moved: u32,
    inputs: Arc<Inputs>,
    arguments: Arguments,
    folder: TempDir,
}

impl Together {
    fn new() -> Self {
        Self::in_folder(tempfile::tempdir().unwrap())
    }

    /// With the unit's disk in the folder `unit` of `folder`.
    fn in_folder(folder: TempDir) -> Self {
        Self::failing(folder, Vec::new())
    }

    /// The same, with an aircraft in which these fail.
    fn failing(folder: TempDir, failures: Vec<PlannedFailure>) -> Self {
        let inputs = Arc::new(Inputs::on_any_port());
        let arguments = Arguments {
            failures,
            ..arguments(&folder, &inputs)
        };
        let host = Host::open_blocking(&arguments).unwrap();
        let station = calling(host.panel_address());
        let arguments = Arguments {
            records: host.records_address(),
            ..arguments
        };
        Self {
            flightgear: started(&folder, &arguments, &inputs),
            host,
            station,
            now: Instant::now(),
            moved: 0,
            inputs,
            arguments,
            folder,
        }
    }

    /// The device calls the host again, as a tablet does that was let go.
    fn call_again(&mut self) {
        let address = self.host.panel_address();
        self.station = calling(address);
    }

    /// Starts FlightGear anew, with the same command.
    fn start_flightgear(&mut self) {
        self.flightgear = started(&self.folder, &self.arguments, &self.inputs);
    }

    /// Lets `seconds` go by in which nothing comes.
    fn wait(&mut self, seconds: f64) {
        let until = self.now + Duration::from_secs_f64(seconds);
        while self.now < until {
            self.now += Duration::from_millis(250);
            assert_eq!(self.host.step_blocking(self.now).unwrap(), Stepped::Alone);
        }
    }

    /// Has the host take the record that is on its way.
    fn step(&mut self) -> Stepped {
        self.now += Duration::from_secs_f64(FRAME_S);
        let began = Instant::now();
        while began.elapsed() < PATIENCE {
            let stepped = self.host.step_blocking(self.now).unwrap();
            if stepped != Stepped::Alone {
                return stepped;
            }
        }
        panic!("the record never came")
    }

    /// One frame of FlightGear.
    fn frame(&mut self) {
        self.flightgear.fly(FRAME_S);
        self.flightgear.send();
        if self.step() == Stepped::Moved {
            self.moved = self.moved.wrapping_add(1);
            self.flightgear.take_controls_blocking();
        }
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

    /// What the device shows once it shows the avionics as they are, with nothing more
    /// coming from FlightGear. A device that was let go, or whose link has ended because the
    /// computer had no time for it, calls again as a real one does.
    fn shown(&mut self) -> Box<Suite> {
        let began = Instant::now();
        while began.elapsed() < PATIENCE {
            if self.station.ended().is_some() {
                self.call_again();
            }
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

    /// Waits until the unit knows what is on its card, which it reads beside the flight.
    fn read_card(&mut self) {
        let began = Instant::now();
        while self.host.suite().updates.slot == DatabaseSlot::Unknown {
            assert!(began.elapsed() < PATIENCE, "the card was never read");
            self.host.step_blocking(self.now).unwrap();
        }
    }

    /// The crew does `actions` at the device, and the host has them when this returns. The
    /// flight stands still meanwhile, or it would depend on the computer how far it went. Behind
    /// them comes one that shows when it is there: the passengers' intercom is of no interest
    /// here.
    fn act(&mut self, actions: &[CrewAction]) {
        let volume = |suite: &Suite| suite.radios.audio.intercom_volume[2];
        let other = if volume(self.host.suite()) == 0.25 {
            0.75
        } else {
            0.25
        };
        let last = CrewAction::Command(Command::Radio(RadioCommand::Intercom(2, other)));
        let began = Instant::now();
        let (mut said, mut is_new) = (false, false);
        while volume(self.host.suite()) != other {
            assert!(began.elapsed() < PATIENCE, "the host never heard the crew");
            if self.station.ended().is_some() {
                // The crew does it again, unless the avionics now shown have it already.
                self.call_again();
                said = false;
                is_new = true;
            }
            if is_new {
                is_new = self
                    .station
                    .latest_blocking(Duration::from_millis(40))
                    .is_none();
            } else if !said {
                let mut all = actions.iter().chain([&last]);
                said = all.all(|action| self.station.send(action).is_ok());
            }
            self.host.step_blocking(self.now).unwrap();
        }
    }

    fn press(&mut self, command: Command) {
        self.act(&[CrewAction::Command(command)]);
    }
}

fn arguments(folder: &TempDir, inputs: &Inputs) -> Arguments {
    let [servos_port, settings_port] = inputs.ports();
    let any = "127.0.0.1:0".parse().unwrap();
    let nowhere = folder.path().join("no data");
    Arguments {
        records: any,
        servos_port,
        settings_port,
        panel: any,
        folder: Some(folder.path().join("unit")),
        navdata: vec![nowhere],
        terrain: Terrain {
            offline: true,
            ..Terrain::default()
        },
        install: None,
        failures: Vec::new(),
    }
}

/// FlightGear as a user starts it, with the files and the command this program gives.
fn started(folder: &TempDir, arguments: &Arguments, inputs: &Arc<Inputs>) -> StandIn {
    let data = folder.path().join("for-flightgear");
    install_blocking(&data).unwrap();
    StandIn::start(&command_line(&data, arguments), Arc::clone(inputs))
}

/// A device that calls the host at `address` until it answers, as a real one does: on a busy
/// computer the first call may be given up before that.
fn calling(address: SocketAddr) -> Station<Received, CrewAction> {
    let began = Instant::now();
    loop {
        match Station::connect_blocking(address, PROTOCOL, PATIENCE) {
            Err(_) if began.elapsed() < PATIENCE => {}
            answered => return answered.unwrap(),
        }
    }
}
