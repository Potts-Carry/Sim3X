//! What goes wrong between the panel and the cockpit.

use std::io;
use std::net::SocketAddr;

/// Why the picture cannot be sent or taken.
#[derive(Debug, thiserror::Error)]
pub enum CockpitError {
    /// The panel's program cannot wait for a cockpit.
    #[error("cannot listen on {address}")]
    Listen {
        /// Where it should have.
        address: SocketAddr,
        /// Why.
        #[source]
        source: io::Error,
    },
    /// The address can be reached from other computers.
    #[error("{0} is not an address of this computer alone")]
    NotLocal(SocketAddr),
    /// The connection broke.
    #[error("the connection broke")]
    Broken(#[from] io::Error),
    /// The other end sent what no such program sends.
    #[error("the other end does not speak this language: {0}")]
    Foreign(&'static str),
    /// The other end is of another version.
    #[error("the panel and the cockpit are of different versions, {other} and {own}")]
    OtherVersion {
        /// The version of this end.
        own: u16,
        /// The version of the other.
        other: u16,
    },
    /// A thread could not be started.
    #[error("cannot start a thread")]
    Thread(#[source] io::Error),
}
