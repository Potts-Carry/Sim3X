//! One connection with a simulator, from the first order to the last.

use std::collections::{BTreeSet, VecDeque};
use std::io::{ErrorKind, Read, Write};
use std::net::{Shutdown, SocketAddr, TcpStream};
use std::time::{Duration, Instant};

use sim3x_beside::PATIENCE;
use sim3x_msfs::{Inbox, Message, Moved, News, Order, Record, Session, WireError};
use tracing::{debug, info, warn};

/// A simulator that does not take an order for so long is gone.
const STUCK: Duration = Duration::from_secs(1);
/// The simulator's time goes on with its frames alone. While it draws none, as when it loads
/// scenery or the computer is busy, the flight stands still, and no sensor has failed. This
/// is how long after a frame of a flight a silence is taken for that, while the connection is
/// there. Another simulator took up to 18 seconds to load a flight, and 6 for another weather.
const STANDS_STILL: Duration = Duration::from_secs(20);
/// So long if its clock is seen to go on meanwhile: only its frames do not come then.
const FLIES_ON: Duration = Duration::from_secs(5);
/// A silence as short as this is only a late frame, through which the servos keep the controls.
/// It has to end before the avionics take the simulator for silent, after a second.
const LATE: Duration = Duration::from_millis(700);
/// As the program ends, the simulator has this long to take the last orders.
const FAREWELL: Duration = Duration::from_millis(300);
/// The orders remembered, to tell which one the simulator could not follow.
const REMEMBERED: usize = 256;

/// Why a connection has ended.
#[derive(Debug, thiserror::Error)]
pub(crate) enum Broken {
    #[error("the simulator has been closed")]
    Closed,
    #[error("the connection was lost")]
    Lost(#[from] std::io::Error),
    #[error("something else than the simulator answers there")]
    Stranger(#[from] WireError),
}

/// A connection.
#[derive(Debug)]
pub(crate) struct Line {
    socket: TcpStream,
    session: Session,
    inbox: Inbox,
    buffer: Vec<u8>,
    sequence: u32,
    /// The last orders, by their running numbers.
    sent: VecDeque<(u32, String)>,
    /// What the simulator has refused, which the log tells once.
    refused: BTreeSet<String>,
    /// When the last frame came, of a flight or of the menus.
    framed: Option<Instant>,
    /// When the last frame of a flight came.
    flown: Option<Instant>,
    /// The aircraft in the last frame.
    pub(crate) last: Option<Box<Record>>,
}

/// Calls the simulator at `address`, and asks for all that is wanted.
pub(crate) fn call_blocking(address: SocketAddr) -> Result<Line, Broken> {
    let socket = TcpStream::connect_timeout(&address, STUCK)?;
    socket.set_nodelay(true)?;
    socket.set_read_timeout(Some(PATIENCE))?;
    socket.set_write_timeout(Some(STUCK))?;
    let mut line = Line {
        socket,
        session: Session::default(),
        inbox: Inbox::default(),
        buffer: vec![0; 1 << 16],
        sequence: 0,
        sent: VecDeque::new(),
        refused: BTreeSet::new(),
        framed: None,
        flown: None,
        last: None,
    };
    line.flush_blocking()?;
    Ok(line)
}

impl Line {
    /// What comes next about the flight, waiting [`PATIENCE`] for it. It is `now` as this begins.
    pub(crate) fn next_blocking(&mut self, now: Instant) -> Result<News, Broken> {
        let until = Instant::now() + PATIENCE;
        loop {
            while let Some(message) = self.inbox.next_message()? {
                let news = self.take(message, now)?;
                self.flush_blocking()?;
                if let News::Record(record) = &news {
                    self.last = Some(record.clone());
                    self.flown = Some(now);
                }
                if news != News::Nothing {
                    return Ok(news);
                }
            }
            if Instant::now() >= until || !self.receive_blocking()? {
                // It sends no frames in a pause, or few.
                return Ok(if self.session.is_paused() {
                    News::Paused
                } else if self.stands_still(now) {
                    News::Silent
                } else {
                    News::Nothing
                });
            }
        }
    }

    /// Whether a flight went on a moment ago, and now no frame comes. In the menus the frames go
    /// on. Other answers may come all the while and mean nothing: the simulator sends what it
    /// was asked for once a second through a standstill too.
    fn stands_still(&self, now: Instant) -> bool {
        let since = |then| now.saturating_duration_since(then);
        let longest = if self.session.flies_on() {
            FLIES_ON
        } else {
            STANDS_STILL
        };
        let flown = self.flown.is_some_and(|flown| since(flown) < longest);
        flown && self.framed.is_some_and(|framed| since(framed) > LATE)
    }

    /// Whether anything came.
    fn receive_blocking(&mut self) -> Result<bool, Broken> {
        match self.socket.read(&mut self.buffer) {
            Ok(0) => Err(Broken::Closed),
            Ok(length) => {
                let bytes = self.buffer.get(..length).unwrap_or_default();
                self.inbox.receive(bytes);
                Ok(true)
            }
            Err(error) if waits(error.kind()) => Ok(false),
            Err(error) => Err(error.into()),
        }
    }

    fn take(&mut self, message: Message, now: Instant) -> Result<News, Broken> {
        if Session::is_frame(&message) {
            self.framed = Some(now);
        }
        match &message {
            Message::Quit => return Err(Broken::Closed),
            Message::Open { name, version } => {
                let version = version.map(|part| part.to_string()).join(".");
                info!(name, version, "the simulator has let the flight deck in");
            }
            Message::Refused { reason, sequence } => self.complain(*reason, *sequence),
            _ => {}
        }
        Ok(self.session.take(message))
    }

    fn complain(&mut self, reason: u32, sequence: u32) {
        let order = self.sent.iter().find(|(number, _)| *number == sequence);
        let about = order.map_or("an order", |(_, about)| about);
        if self.refused.insert(about.to_owned()) {
            warn!(reason, about, "the simulator could not follow an order");
        }
    }

    /// Puts the controls where the servos have them.
    pub(crate) fn move_controls_blocking(&mut self, controls: Moved) -> Sent {
        self.session.move_controls(controls);
        self.flush_blocking()
    }

    /// Where the controls were sent last, unless they were let go of.
    pub(crate) const fn moved(&self) -> Option<Moved> {
        self.session.moved()
    }

    /// Turns the simulator's own autopilot off.
    pub(crate) fn turn_rival_off_blocking(&mut self) -> Sent {
        self.session.turn_rival_off();
        self.flush_blocking()
    }

    /// Gives the pilot the controls back.
    pub(crate) fn release_controls_blocking(&mut self) -> Sent {
        self.session.release_controls();
        self.flush_blocking()
    }

    fn flush_blocking(&mut self) -> Sent {
        let orders = self.session.orders();
        self.send_blocking(&orders)
    }

    pub(crate) fn send_blocking(&mut self, orders: &[Order]) -> Sent {
        let mut packets = Vec::new();
        for order in orders {
            debug!(about = order.about(), "sent");
            packets.extend(order.packet(self.sequence));
            if self.sent.len() >= REMEMBERED {
                self.sent.pop_front();
            }
            let order = (self.sequence, order.about().to_owned());
            self.sent.push_back(order);
            self.sequence = self.sequence.wrapping_add(1);
        }
        self.socket.write_all(&packets)?;
        Ok(())
    }
}

/// How sending went.
pub(crate) type Sent = Result<(), Broken>;

/// The last orders would be lost if the connection were closed with something in it that was
/// not read.
impl Drop for Line {
    fn drop(&mut self) {
        let until = Instant::now() + FAREWELL;
        if self.socket.shutdown(Shutdown::Write).is_err() {
            return;
        }
        while Instant::now() < until {
            match self.socket.read(&mut self.buffer) {
                Ok(0) => return,
                Err(error) if !waits(error.kind()) => return,
                _ => {}
            }
        }
    }
}

const fn waits(kind: ErrorKind) -> bool {
    matches!(
        kind,
        ErrorKind::WouldBlock | ErrorKind::TimedOut | ErrorKind::Interrupted
    )
}
