//! The lines that go to and from FlightGear over UDP.

#[cfg(test)]
mod tests;

use std::io::ErrorKind;
use std::net::{IpAddr, SocketAddr, UdpSocket};
use std::time::Instant;

use sim3x_avionics::Suite;
use sim3x_beside::{Heard, PATIENCE, Simulator};
use sim3x_flightgear::{Moved, ProtocolError, Record, settings};
use tracing::{info, warn};

use crate::aircraft::Aircraft;
use crate::{Arguments, HostError};

/// Larger than any datagram, so that none is cut off here.
const DATAGRAM: usize = 65_536;

/// The connection with one FlightGear.
#[derive(Debug)]
pub(crate) struct Lines {
    socket: UdpSocket,
    address: SocketAddr,
    servos_port: u16,
    settings_port: u16,
    /// The FlightGear that is listened to.
    from: Option<SocketAddr>,
    buffer: Vec<u8>,
    /// What the user has been told of since the last good record.
    told: Told,
}

/// Troubles that are told of once, and not with every record.
#[derive(Debug, Clone, Copy, Default)]
struct Told {
    unreadable: bool,
    stranger: bool,
    unsent: bool,
}

impl Lines {
    pub(crate) fn bind(arguments: &Arguments) -> Result<Self, HostError> {
        let address = arguments.records;
        let failed = |source| HostError::Listen { address, source };
        let socket = UdpSocket::bind(address).map_err(failed)?;
        socket.set_read_timeout(Some(PATIENCE)).map_err(failed)?;
        let address = socket.local_addr().map_err(failed)?;
        Ok(Self {
            socket,
            address,
            servos_port: arguments.servos_port,
            settings_port: arguments.settings_port,
            from: None,
            buffer: vec![0; DATAGRAM],
            told: Told::default(),
        })
    }

    /// Where the records come in.
    pub(crate) const fn address(&self) -> SocketAddr {
        self.address
    }

    /// The next record, waiting [`PATIENCE`] for it. Only one FlightGear is listened to:
    /// another has its turn when that is `deaf`, and nothing has come from it for a while.
    fn record_blocking(&mut self, deaf: bool) -> Result<Option<Record>, HostError> {
        let (length, from) = match self.socket.recv_from(&mut self.buffer) {
            Ok(received) => received,
            // Some systems tell the receiver that nobody took what was sent.
            Err(error) if passes(error.kind()) => return Ok(None),
            Err(error) => return Err(HostError::Receive(error)),
        };
        if self.from.is_some_and(|known| known != from) && !deaf {
            if !self.told.stranger {
                warn!(%from, "records of a second FlightGear are left alone");
                self.told.stranger = true;
            }
            return Ok(None);
        }
        let line = self.buffer.get(..length).unwrap_or_default();
        match Record::read(line) {
            Ok(record) => {
                if self.from != Some(from) {
                    info!(%from, "listening to FlightGear");
                    self.from = Some(from);
                    self.told = Told::default();
                }
                self.told.unreadable = false;
                Ok(Some(record))
            }
            Err(error) => {
                self.complain(&error, from);
                Ok(None)
            }
        }
    }

    fn complain(&mut self, error: &ProtocolError, from: SocketAddr) {
        if !self.told.unreadable {
            let error = error as &dyn std::error::Error;
            warn!(
                error,
                %from,
                "FlightGear sends something else; write its files again with --write-protocol"
            );
            self.told.unreadable = true;
        }
    }

    fn send(&mut self, line: &str, port: u16) {
        let Some(ip) = self.from.map(|from| from.ip()) else {
            return;
        };
        let sent = self.socket.send_to(line.as_bytes(), at(ip, port));
        match sent {
            Ok(_) => self.told.unsent = false,
            // The next line says it all again.
            Err(error) if !self.told.unsent => {
                warn!(%error, port, "FlightGear does not take a line");
                self.told.unsent = true;
            }
            Err(_) => {}
        }
    }
}

/// FlightGear takes a control only from a line that is sent, so that there is nothing to do
/// when the servos let go.
impl Simulator for Lines {
    const NAME: &'static str = "FlightGear";
    type Equipment = Aircraft;
    /// A line for the radios, the transponder and the altimeter.
    type Settings = String;
    type Error = HostError;

    fn next_blocking(&mut self, _: Instant, deaf: bool) -> Result<Heard<Record>, HostError> {
        let record = self.record_blocking(deaf)?;
        Ok(record.map_or(Heard::Nothing, Heard::Record))
    }

    fn send_controls(&mut self, moved: &Moved) {
        self.send(&moved.line(), self.servos_port);
    }

    fn settings(suite: &Suite) -> String {
        settings(suite)
    }

    fn send_settings(&mut self, line: &String) {
        self.send(line, self.settings_port);
    }
}

const fn at(ip: IpAddr, port: u16) -> SocketAddr {
    SocketAddr::new(ip, port)
}

/// Whether receiving goes on after a failure of this `kind`.
fn passes(kind: ErrorKind) -> bool {
    matches!(
        kind,
        ErrorKind::WouldBlock
            | ErrorKind::TimedOut
            | ErrorKind::Interrupted
            | ErrorKind::ConnectionReset
            | ErrorKind::ConnectionRefused
    )
}
