//! Why the flight deck does not run beside FlightGear.

use std::net::SocketAddr;
use std::path::PathBuf;

use sim_glass_link::LinkError;
use sim3x_panel::StorageError;

/// Why the flight deck does not run beside FlightGear.
#[derive(Debug, thiserror::Error)]
pub enum HostError {
    /// FlightGear's records cannot be received.
    #[error("cannot receive FlightGear's records on {address}")]
    Listen {
        /// Where they were to come.
        address: SocketAddr,
        /// Why.
        #[source]
        source: std::io::Error,
    },
    /// Receiving FlightGear's records failed.
    #[error("receiving FlightGear's records failed")]
    Receive(#[source] std::io::Error),
    /// The panel cannot be shown on other devices.
    #[error("the panel cannot be shown")]
    Panel(#[from] LinkError),
    /// The memory and the card of the unit cannot be kept.
    #[error("the panel's memory and its card cannot be kept")]
    Storage(#[from] StorageError),
    /// This user has no place for what programs keep.
    #[error("there is no place for the panel's memory and its card; name a folder with --folder")]
    NoFolder,
    /// A file FlightGear is to read cannot be written.
    #[error("cannot write {} for FlightGear", path.display())]
    Install {
        /// Which.
        path: PathBuf,
        /// Why.
        #[source]
        source: std::io::Error,
    },
    /// The program cannot be told to stop, and so could not keep the unit's memory.
    #[error("cannot listen for the signal to stop")]
    Signal(#[source] std::io::Error),
}
