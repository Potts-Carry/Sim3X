//! The side of the program that wants to know.

use std::io;
use std::net::{Ipv4Addr, SocketAddr, UdpSocket};

use crate::air::{Air, Point};
use crate::wire;

/// Datagrams that are looked at in one call, at most.
const LOOKED_AT: usize = 16;

/// What the simulator told.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Answer {
    /// The number [`Asker::ask`] gave the question.
    pub number: u32,
    /// The air. None where the simulator does not know it.
    pub air: Option<Air>,
}

/// Asks a plugin on this computer for the air.
#[derive(Debug)]
pub struct Asker {
    socket: UdpSocket,
    /// The number of the last question.
    number: u32,
}

impl Asker {
    /// Asks at `address`, whether or not there is anybody yet.
    ///
    /// # Errors
    ///
    /// When there can be no way there, as to another computer.
    pub fn open(address: SocketAddr) -> io::Result<Self> {
        let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0))?;
        socket.connect(address)?;
        socket.set_nonblocking(true)?;
        Ok(Self { socket, number: 0 })
    }

    /// Asks for the air at `point`, and gives the number the answer will have. There may never
    /// be one.
    pub fn ask(&mut self, point: &Point) -> u32 {
        self.number = self.number.wrapping_add(1);
        // It is the same whether the question is lost here or on its way.
        self.socket.send(&wire::question(self.number, point)).ok();
        self.number
    }

    /// The next answer that has come. This never waits.
    pub fn answer(&mut self) -> Option<Answer> {
        let mut buffer = [0; wire::ANSWER_LENGTH + 1];
        for _ in 0..LOOKED_AT {
            let length = match self.socket.recv(&mut buffer) {
                Ok(length) => length,
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => return None,
                // Word that nobody took a question.
                Err(_) => continue,
            };
            let datagram = buffer.get(..length).unwrap_or_default();
            if let Some((number, air)) = wire::read_answer(datagram) {
                return Some(Answer { number, air });
            }
        }
        None
    }
}
