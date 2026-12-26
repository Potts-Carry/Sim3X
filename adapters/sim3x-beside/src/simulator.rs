//! What a simulator has to offer for the avionics to fly in its aircraft.

use std::time::{Duration, Instant};

use sim_glass_link::LinkError;
use sim3x_avionics::Suite;
use sim3x_avionics::earth::LatLon;
use sim3x_avionics::sensed::{Sensed, Yoke};
use sim3x_avionics::suite::afcs::ServoCommands;
use sim3x_panel::StorageError;

use crate::{Answer, Place};

/// The longest wait for a record. The crew at the panel waits as long for an answer while
/// the simulator says nothing.
pub const PATIENCE: Duration = Duration::from_millis(20);
/// Settings are sent this often though none has changed, since the simulator may have been
/// started again or have missed some.
const AGAIN: Duration = Duration::from_secs(1);

/// The sensors and the servos of an aircraft that a simulator flies. The default is as they
/// are when their power comes on: they are made anew for every flight.
pub trait Equipment: Default {
    /// What the simulator tells of one moment.
    type Record;
    /// Where the controls are to go.
    type Controls;

    /// The clock of the simulation, seconds. It stands still in a pause. Nothing can be said
    /// of a record without it. Two records with the same clock are a pause, too.
    fn clock_s(record: &Self::Record) -> Option<f64>;

    /// Where the aircraft is, by which one that was put elsewhere is known.
    fn at(record: &Self::Record) -> Option<LatLon>;

    /// The buttons on the yoke in the aircraft.
    fn yoke(record: &Self::Record) -> Yoke;

    /// A press of the disconnect in the aircraft goes on, and the next begins after it. That
    /// is while the button is held, unless the simulator tells of a hold in pieces.
    fn disconnects(record: &Self::Record) -> bool {
        Self::yoke(record).disconnect
    }

    /// The button for a takeoff or a go-around is held in the aircraft. A simulator that does
    /// not tell of it has none.
    fn goes_around(record: &Self::Record) -> bool {
        let _ = record;
        false
    }

    /// The simulator's own autopilot is on. One that does not tell of it has none. It must not
    /// come on by a key that a panel in the cockpit has taken, or one press would count twice.
    fn has_rival(record: &Self::Record) -> bool {
        let _ = record;
        false
    }

    /// What the sensors read, and the servos report, in the moment `record` tells of, `dt_s`
    /// after the one before. `yoke` has the hands at the panels on it too; `uptime_s` is how
    /// long the avionics have been on. The volts of the engine's gauges are those of the bus
    /// the avionics live on, zero when it is dead: by them the deck takes the power away. A
    /// simulator that does not tell them gives none.
    fn sense(&mut self, record: &Self::Record, yoke: Yoke, uptime_s: f64, dt_s: f64) -> Sensed;

    /// Moves the controls for `dt_s`, which is more than none, as the avionics that read
    /// `sensed` ask, or as the `yoke` does. Gives nothing while the pilot has them.
    fn drive(
        &mut self,
        record: &Self::Record,
        asked: &ServoCommands,
        yoke: Yoke,
        sensed: &Sensed,
        dt_s: f64,
    ) -> Option<Self::Controls>;

    /// Has the sensors and the servos begin anew in the same flight, after a silence or a time
    /// without power. Servos that have left something on the controls keep it in mind here, and
    /// take it back the next time they are [driven](Self::drive).
    fn rest(&mut self) {
        *self = Self::default();
    }

    /// Lets go of the controls for good, and gives what is still to be sent for that.
    fn let_go(&mut self) -> Option<Self::Controls> {
        None
    }
}

/// What came from a simulator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Heard<R> {
    /// Nothing of use.
    Nothing,
    /// It stands still, and has no record to tell of that. It is to say so again and again:
    /// after a silence only a record brings the sensors back.
    Paused,
    /// It says nothing, though it is there: it loads, or the way to it is broken. That is to be
    /// said again and again, too. The avionics wait as in a pause, but nobody knows whether the
    /// aircraft does, so the devices soon say that the simulator does not answer.
    Silent,
    /// A record.
    Record(R),
}

/// The record a simulator sends.
pub type RecordOf<S> = <<S as Simulator>::Equipment as Equipment>::Record;
/// The controls a simulator takes.
pub type ControlsOf<S> = <<S as Simulator>::Equipment as Equipment>::Controls;

/// The connection with a simulator.
pub trait Simulator {
    /// What it is called, for the user and for the devices that show the panel.
    const NAME: &'static str;
    /// The sensors and the servos of its aircraft.
    type Equipment: Equipment;
    /// What is set on the panel for equipment that the simulator has.
    type Settings: PartialEq;
    /// Why the flight deck does not run beside it.
    type Error: From<LinkError> + From<StorageError>;

    /// Waits for what comes next, for [`PATIENCE`] at most. It is `now` as this begins, and by
    /// no other clock is a silence of the simulator to be measured: the avionics go by this one
    /// too. `deaf` is whether nothing of use has come for longer than a frame may take, so that
    /// another sender may have its turn.
    ///
    /// # Errors
    ///
    /// When nothing can be received any more.
    fn next_blocking(
        &mut self,
        now: Instant,
        deaf: bool,
    ) -> Result<Heard<RecordOf<Self>>, Self::Error>;

    /// Puts the controls there. The servos have them from now on.
    fn send_controls(&mut self, controls: &ControlsOf<Self>);

    /// Gives the pilot the controls back. It is called once after the controls were sent, when
    /// the servos let go of them, and also in a pause, in a silence, as another flight begins
    /// and before the program ends. A simulator that takes a control only for the moment it is
    /// sent has nothing to do.
    fn release_controls(&mut self) {}

    /// Turns the simulator's own autopilot off once, after its key was pressed to disconnect
    /// that of the avionics. One without [such a key](Equipment::has_rival) has nothing to do.
    fn turn_rival_off(&mut self) {}

    /// What is set in `suite` for the equipment of the simulator.
    fn settings(suite: &Suite) -> Self::Settings;

    /// Whether `settings` are to be sent now. `sent_ago` is how long ago the same were sent,
    /// and nothing if others were sent last. Unless told otherwise they are sent when they
    /// change and every second; a simulator that tells how its equipment is set needs them
    /// only while that differs.
    fn wants(&self, settings: &Self::Settings, sent_ago: Option<Duration>) -> bool {
        let _ = settings;
        sent_ago.is_none_or(|ago| ago >= AGAIN)
    }

    /// Sets the equipment of the simulator.
    fn send_settings(&mut self, settings: &Self::Settings);

    /// Asks the simulator for its air at `place`, for a weather report. One that does not tell of
    /// it need not do anything: the panel then has no weather. What the simulator tells must be
    /// of the world it flies in, and never of the real one beside it.
    fn ask_air(&mut self, place: Place) {
        let _ = place;
    }

    /// The next answer that has come, without waiting for one.
    fn air(&mut self) -> Option<Answer> {
        None
    }
}
