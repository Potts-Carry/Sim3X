//! The simulator, whether it runs or not.

use std::net::SocketAddr;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use sim3x_avionics::Suite;
use sim3x_beside::{Heard, PATIENCE, Simulator};
use sim3x_msfs::{Moved, News, Record, Settings};
use tracing::{info, warn};

use crate::HostError;
use crate::aircraft::Aircraft;
use crate::line::{Broken, Line, Sent, call_blocking};

/// A simulator that is not there is called again after this long.
const AGAIN: Duration = Duration::from_secs(1);
/// The simulator has this long to do what it was told before it is told again.
const DONE: Duration = Duration::from_secs(1);

/// The connection with the simulator, or the attempts to have one.
#[derive(Debug)]
pub(crate) struct Msfs {
    address: SocketAddr,
    line: Option<Line>,
    /// A call that has not been answered. It is made beside everything else, as a computer
    /// may take a second to say that nobody listens.
    call: Option<JoinHandle<Result<Line, Broken>>>,
    called: Option<Instant>,
    /// The user knows that it is not there.
    told: bool,
    /// What was on the controls as a connection was lost, with a push in it.
    left: Option<Moved>,
    /// Since when it is being taken back over the next connection.
    taking: Option<Instant>,
}

impl Msfs {
    pub(crate) const fn at(address: SocketAddr) -> Self {
        Self {
            address,
            line: None,
            call: None,
            called: None,
            told: false,
            left: None,
            taking: None,
        }
    }

    /// Calls the simulator, and waits [`PATIENCE`] for the answer.
    fn call_blocking(&mut self) {
        let due = self.called.is_none_or(|called| called.elapsed() >= AGAIN);
        if self.call.is_none() && due {
            let address = self.address;
            self.called = Some(Instant::now());
            self.call = Some(std::thread::spawn(move || call_blocking(address)));
        }
        std::thread::sleep(PATIENCE);
        let Some(call) = self.call.take_if(|call| call.is_finished()) else {
            return;
        };
        match call.join() {
            Ok(Ok(line)) => {
                info!(address = %self.address, "connected to the simulator");
                self.line = Some(line);
                self.told = false;
            }
            Ok(Err(error)) if !self.told => {
                let error = &error as &dyn std::error::Error;
                info!(address = %self.address, error, "waiting for the simulator");
                self.told = true;
            }
            _ => {}
        }
    }

    /// Ends the connection if that is what came of using it.
    fn ended<T>(&mut self, used: Result<T, Broken>) -> Option<T> {
        used.map_err(|error| {
            let error = &error as &dyn std::error::Error;
            warn!(error, "the simulator is gone; it is waited for");
            if let Some(moved) = self.line.take().and_then(|line| line.moved()) {
                self.left = Some(moved);
                self.taking = None;
            }
            self.called = Some(Instant::now());
        })
        .ok()
    }

    /// Takes back what envelope protection had put on the trims as the connection was lost: the
    /// avionics begin anew over another, and know nothing of it. Tells whether the trims of
    /// `record` still have it at `now`. An aircraft that is trimmed otherwise is another one, or
    /// its pilot has trimmed it.
    fn is_pushed(&mut self, record: &Record, now: Instant) -> bool {
        let taking = *self.taking.get_or_insert(now);
        let Some(left) = self
            .left
            .filter(|left| now.saturating_duration_since(taking) < DONE && left.is_left_in(record))
        else {
            self.left = None;
            return false;
        };
        self.with(|line| line.send_blocking(&left.without_push()));
        true
    }

    fn with(&mut self, send_blocking: impl FnOnce(&mut Line) -> Sent) {
        if let Some(sent) = self.line.as_mut().map(send_blocking) {
            self.ended(sent);
        }
    }
}

impl Simulator for Msfs {
    const NAME: &'static str = "Microsoft Flight Simulator";
    type Equipment = Aircraft;
    type Settings = Settings;
    type Error = HostError;

    fn next_blocking(
        &mut self,
        now: Instant,
        _deaf: bool,
    ) -> Result<Heard<Box<Record>>, HostError> {
        let Some(line) = &mut self.line else {
            self.call_blocking();
            return Ok(Heard::Nothing);
        };
        let news = line.next_blocking(now);
        Ok(match self.ended(news) {
            // The avionics wait for trims that nobody pushes at.
            Some(News::Record(record)) if self.is_pushed(&record, now) => Heard::Paused,
            Some(News::Record(record)) => Heard::Record(record),
            Some(News::Paused) => Heard::Paused,
            Some(News::Silent) => Heard::Silent,
            Some(News::Nothing) | None => Heard::Nothing,
        })
    }

    fn send_controls(&mut self, controls: &Moved) {
        self.with(|line| line.move_controls_blocking(*controls));
    }

    fn release_controls(&mut self) {
        let moved = self.line.as_ref().and_then(Line::moved);
        self.with(Line::release_controls_blocking);
        if self.line.is_none() && moved.is_some() {
            // It never came to the simulator.
            self.left = moved;
            self.taking = None;
        }
    }

    fn turn_rival_off(&mut self) {
        self.with(Line::turn_rival_off_blocking);
    }

    fn settings(suite: &Suite) -> Settings {
        Settings::of(suite)
    }

    /// Whether the aircraft has something set otherwise.
    fn wants(&self, settings: &Settings, sent_ago: Option<Duration>) -> bool {
        let last = self.line.as_ref().and_then(|line| line.last.as_ref());
        sent_ago.is_none_or(|ago| ago >= DONE)
            && last.is_some_and(|record| !settings.orders(record).is_empty())
    }

    fn send_settings(&mut self, settings: &Settings) {
        self.with(|line| {
            let orders = line.last.as_ref().map(|record| settings.orders(record));
            line.send_blocking(&orders.unwrap_or_default())
        });
    }
}
