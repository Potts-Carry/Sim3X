//! The connection with X-Plane over UDP.

use std::collections::VecDeque;
use std::io::{Error, ErrorKind};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, UdpSocket};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use sim3x_avionics::Suite;
use sim3x_beside::{Answer, Heard, PATIENCE, Place, Simulator};
use sim3x_xplane::{Controls, Pressed, Record, RecordError, Settings, requests, silences};
use tracing::{debug, info, warn};

use crate::HostError;
use crate::air::AirLink;
use crate::aircraft::Aircraft;
use crate::standstill::Standstill;

/// Larger than any datagram, so that none is cut off here.
const DATAGRAM: usize = 65_536;
/// Requests sent at a time, a step apart. X-Plane loses some of more than it takes in a frame.
const AT_A_TIME: usize = 30;
/// X-Plane is asked again after this long without a record: it may have been started since.
const ASK_AGAIN: Duration = Duration::from_secs(2);
/// X-Plane's time goes on with its frames alone. While it draws none, as when it loads scenery
/// or the computer is busy, the simulation stands still, and no sensor has failed. This is how
/// long a silence is taken for that, unless X-Plane is gone. It loaded flights for up to 18
/// seconds, and another weather for 6.
const STANDS_STILL: Duration = Duration::from_secs(20);
/// While it says nothing it is knocked at this often. One that has forgotten who asked, and
/// flies on, answers. One that is gone has nobody at its port, which Windows tells.
const KNOCK: Duration = Duration::from_millis(500);
/// A silence as short as this is only a late frame, through which the servos keep the controls.
/// It has to end before the avionics take the simulator for silent, after a second.
const LATE: Duration = Duration::from_millis(700);
/// The longest wait, as the program ends, for X-Plane to tell that the servos are off.
const FAREWELL: Duration = Duration::from_millis(500);

/// Who has hold of the servos in X-Plane.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Hold {
    /// Not known yet: a flight deck that was killed may have left them engaged.
    Unknown,
    /// The autopilot of this flight deck.
    Taken,
    /// It let go, and X-Plane has not told yet that it did, too.
    Leaving,
    /// Not this flight deck.
    Free,
}

/// The connection with one X-Plane.
#[derive(Debug)]
pub(crate) struct Link {
    socket: UdpSocket,
    xplane: SocketAddr,
    buffer: Vec<u8>,
    /// Requests that are still to be sent.
    asking: VecDeque<Vec<u8>>,
    /// When X-Plane was asked last.
    asked: Option<Instant>,
    standstill: Standstill,
    /// The buttons that were held in flight since the last record that the avionics had.
    pressed: Pressed,
    /// When the last record came.
    heard: Option<Instant>,
    /// When X-Plane was knocked at last.
    knocked: Option<Instant>,
    /// Nobody took what was sent since the last record: X-Plane has been closed.
    gone: bool,
    hold: Hold,
    /// The user has been told that X-Plane does not take what is sent.
    told: bool,
    /// The way to X-Plane's plugin, which tells of the weather.
    air: Option<AirLink>,
}

impl Link {
    /// Asks the X-Plane at `xplane`, and its plugin at `air`.
    pub(crate) fn open(xplane: SocketAddr, air: SocketAddr) -> Result<Self, HostError> {
        let failed = |source| HostError::Connect {
            address: xplane,
            source,
        };
        // Nobody but this computer needs to reach it, unless X-Plane is on another.
        let own = match xplane.ip() {
            ip if ip.is_loopback() => ip,
            IpAddr::V4(_) => Ipv4Addr::UNSPECIFIED.into(),
            IpAddr::V6(_) => Ipv6Addr::UNSPECIFIED.into(),
        };
        let socket = UdpSocket::bind((own, 0)).map_err(failed)?;
        socket.set_read_timeout(Some(PATIENCE)).map_err(failed)?;
        info!(address = %xplane, "asking X-Plane for its datarefs");
        Ok(Self {
            socket,
            xplane,
            buffer: vec![0; DATAGRAM],
            asking: VecDeque::new(),
            asked: None,
            standstill: Standstill::default(),
            pressed: Pressed::default(),
            heard: None,
            knocked: None,
            gone: false,
            hold: Hold::Unknown,
            told: false,
            air: AirLink::open(air, xplane),
        })
    }

    /// Sends some of what is still to be asked, and asks for everything again if X-Plane has
    /// been silent for long.
    fn ask(&mut self, now: Instant, deaf: bool) {
        let since = self.asked.map(|asked| now.saturating_duration_since(asked));
        if deaf && self.asking.is_empty() && since.is_none_or(|since| since >= ASK_AGAIN) {
            self.asking = requests().into();
            self.asked = Some(now);
        }
        let some = self.asking.len().min(AT_A_TIME);
        let some: Vec<Vec<u8>> = self.asking.drain(..some).collect();
        self.send(&some);
    }

    /// Whether the simulation is taken to stand still: X-Plane has said nothing for more than a
    /// late frame, but it is there. It is knocked at meanwhile, by the first of the requests.
    fn stands_still(&mut self, now: Instant) -> bool {
        let since = |then| now.saturating_duration_since(then);
        let silence = self.heard.map(since);
        let stands = silence.is_some_and(|silence| silence > LATE && silence < STANDS_STILL);
        if self.gone || !stands {
            return false;
        }
        if self.knocked.map(since).is_none_or(|since| since >= KNOCK) {
            self.knocked = Some(now);
            let first: Vec<Vec<u8>> = requests().into_iter().take(1).collect();
            self.send(&first);
        }
        true
    }

    fn send(&mut self, datagrams: &[Vec<u8>]) {
        for datagram in datagrams {
            match self.socket.send_to(datagram, self.xplane) {
                Ok(_) => self.told = false,
                // It is all said again before long.
                Err(error) if !self.told => {
                    warn!(%error, "X-Plane cannot be reached");
                    self.told = true;
                }
                Err(_) => {}
            }
        }
    }

    /// The newest record, waiting [`PATIENCE`] for one. Those that a busy computer left
    /// waiting are passed over, so that the servos do not work on what is past. The buttons on the
    /// yoke are not: a pilot who pressed one meanwhile does not do it again.
    fn record_blocking(&mut self, now: Instant) -> Result<Option<Record>, HostError> {
        let mut newest = self.next(now, false)?;
        while newest.is_some() {
            match self.next(now, true)? {
                None => break,
                newer => newest = newer,
            }
        }
        Ok(newest)
    }

    /// The next record, or none if none comes, or something else does.
    fn next(&mut self, now: Instant, at_once: bool) -> Result<Option<Record>, HostError> {
        let set = self.socket.set_nonblocking(at_once);
        set.map_err(HostError::Receive)?;
        let (length, from) = match self.socket.recv_from(&mut self.buffer) {
            Ok(received) => received,
            // Windows tells the receiver that nobody took what was sent.
            Err(error) if passes(&error) => {
                self.gone |= is_refused(&error);
                return Ok(None);
            }
            Err(error) => return Err(HostError::Receive(error)),
        };
        // X-Plane answers from another port than it listens at.
        if from.ip() != self.xplane.ip() {
            return Ok(None);
        }
        let datagram = self.buffer.get(..length).unwrap_or_default();
        match Record::read(datagram, today_s()) {
            Ok(record) => {
                let record = record.after_passing_over(self.pressed);
                if !record.is_paused() && !record.is_replay() {
                    self.pressed = record.pressed();
                }
                Ok(Some(record))
            }
            Err(RecordError::Incomplete { missing }) => {
                self.ask_for(now, &missing);
                Ok(None)
            }
            Err(error) => {
                debug!(%error, "X-Plane sends something else");
                Ok(None)
            }
        }
    }

    /// Asks again for what never came, once those that are on their way have had their time.
    fn ask_for(&mut self, now: Instant, missing: &[usize]) {
        let since = self.asked.map(|asked| now.saturating_duration_since(asked));
        let waited = since.is_some_and(|since| since >= ASK_AGAIN);
        if self.asking.is_empty() && waited {
            let numbered = requests().into_iter().enumerate();
            self.asking = numbered
                .filter(|(index, _)| missing.contains(index))
                .map(|(_, request)| request)
                .collect();
            self.asked = Some(now);
        }
    }

    /// Sees by `record` that X-Plane has let go of the servos too, and tells it again if not.
    fn see_off(&mut self, record: &Record) {
        self.hold = match (self.hold, record.has_servos()) {
            (Hold::Unknown, true) => {
                warn!("the autopilot's servos were left engaged: taking them off the controls");
                Hold::Leaving
            }
            (Hold::Unknown | Hold::Leaving, false) => Hold::Free,
            (hold, _) => hold,
        };
        if self.hold == Hold::Leaving {
            self.send(&Controls::release());
        }
    }
}

impl Simulator for Link {
    const NAME: &'static str = "X-Plane";
    type Equipment = Aircraft;
    type Settings = Settings;
    type Error = HostError;

    fn next_blocking(&mut self, now: Instant, deaf: bool) -> Result<Heard<Record>, HostError> {
        self.ask(now, deaf);
        let Some(record) = self.record_blocking(now)? else {
            return Ok(if self.stands_still(now) {
                Heard::Silent
            } else {
                Heard::Nothing
            });
        };
        self.heard = Some(now);
        self.gone = false;
        self.see_off(&record);
        let heard = self.standstill.hear(record, deaf);
        if matches!(heard, Heard::Record(_)) {
            self.pressed = Pressed::default();
        }
        Ok(heard)
    }

    fn send_controls(&mut self, controls: &Controls) {
        self.hold = Hold::Taken;
        self.send(&controls.datagrams());
    }

    fn release_controls(&mut self) {
        self.hold = Hold::Leaving;
        self.send(&Controls::release());
    }

    fn settings(suite: &Suite) -> Settings {
        Settings::of(suite)
    }

    fn send_settings(&mut self, settings: &Settings) {
        self.send(&settings.datagrams());
    }

    fn ask_air(&mut self, place: Place) {
        if let Some(air) = &mut self.air {
            air.ask(place);
        }
    }

    fn air(&mut self) -> Option<Answer> {
        self.air.as_mut()?.answer()
    }
}

/// The servos are off when the program ends, whatever ended it, short of being killed.
impl Drop for Link {
    fn drop(&mut self) {
        if self.hold == Hold::Taken {
            self.release_controls();
        }
        let until = Instant::now() + FAREWELL;
        while self.hold == Hold::Leaving && Instant::now() < until {
            match self.record_blocking(Instant::now()) {
                Ok(Some(record)) => self.see_off(&record),
                Ok(None) => {}
                Err(_) => break,
            }
        }
        if self.hold == Hold::Leaving {
            warn!("X-Plane did not tell that the servos are off the controls");
        }
        for some in silences().chunks(AT_A_TIME) {
            self.send(some);
            std::thread::sleep(PATIENCE);
        }
    }
}

/// The time on the clock of this computer, seconds from 1970.
fn today_s() -> f64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |since| since.as_secs_f64())
}

/// Whether receiving goes on after `error`.
fn passes(error: &Error) -> bool {
    let waits = matches!(
        error.kind(),
        ErrorKind::WouldBlock | ErrorKind::TimedOut | ErrorKind::Interrupted
    );
    waits || is_refused(error)
}

/// Whether `error` tells that nobody is there to take what was sent.
fn is_refused(error: &Error) -> bool {
    matches!(
        error.kind(),
        ErrorKind::ConnectionReset | ErrorKind::ConnectionRefused
    )
}
