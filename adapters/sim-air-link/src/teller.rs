//! The side of the plugin.

#[cfg(test)]
mod tests;

use std::io;
use std::net::{Ipv4Addr, SocketAddr, UdpSocket};
use std::time::{Duration, Instant};

use crate::air::{Air, Point};
use crate::wire;

/// The least time between two questions that are given out.
const APART: Duration = Duration::from_millis(100);
/// Datagrams that are looked at in one call, at most.
const LOOKED_AT: usize = 4;

/// A question that waits for its answer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Question {
    /// Where the air is asked for.
    pub point: Point,
    number: u32,
    from: SocketAddr,
}

/// Tells programs on this computer of the air.
#[derive(Debug)]
pub struct Teller {
    socket: UdpSocket,
    /// When a question was last given out.
    last: Option<Instant>,
}

impl Teller {
    /// Waits for questions at `port` of this computer, where no other computer can ask. Port 0
    /// takes any that is free.
    ///
    /// # Errors
    ///
    /// When the port is taken, as by a second simulator.
    pub fn open(port: u16) -> io::Result<Self> {
        let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, port))?;
        socket.set_nonblocking(true)?;
        Ok(Self { socket, last: None })
    }

    /// Where it waits.
    ///
    /// # Errors
    ///
    /// When the system does not say.
    pub fn address(&self) -> io::Result<SocketAddr> {
        self.socket.local_addr()
    }

    /// The next question, if there is one and it is time for it. It is `now`. This never waits,
    /// and is meant to be called once in a frame.
    pub fn question(&mut self, now: Instant) -> Option<Question> {
        let since = self.last.map(|last| now.saturating_duration_since(last));
        if since.is_some_and(|since| since < APART) {
            return None;
        }
        let mut buffer = [0; wire::QUESTION_LENGTH + 1];
        for _ in 0..LOOKED_AT {
            let (length, from) = match self.socket.recv_from(&mut buffer) {
                Ok(received) => received,
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => return None,
                // One too long, or word that nobody took an answer.
                Err(_) => continue,
            };
            let datagram = buffer.get(..length).unwrap_or_default();
            if let Some((number, point)) = wire::read_question(datagram) {
                self.last = Some(now);
                return Some(Question {
                    point,
                    number,
                    from,
                });
            }
        }
        None
    }

    /// Answers `question`: with the `air`, or that it is not known. Air that there cannot be is
    /// not known either.
    pub fn answer(&self, question: &Question, air: Option<&Air>) {
        let datagram = wire::answer(question.number, air);
        // Whoever has gone does not miss it, and whoever is there asks again.
        self.socket.send_to(&datagram, question.from).ok();
    }
}
