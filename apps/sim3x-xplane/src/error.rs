//! Why the flight deck does not run beside X-Plane.

use std::net::SocketAddr;

use sim_glass_link::LinkError;
use sim3x_panel::StorageError;

/// Why the flight deck does not run beside X-Plane.
#[derive(Debug, thiserror::Error)]
pub enum HostError {
    /// There is no way to X-Plane.
    #[error("cannot speak to X-Plane at {address}")]
    Connect {
        /// Where it was to be.
        address: SocketAddr,
        /// Why.
        #[source]
        source: std::io::Error,
    },
    /// Receiving X-Plane's datarefs failed.
    #[error("receiving X-Plane's datarefs failed")]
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
    /// The program cannot be told to stop, and so could not give the controls back.
    #[error("cannot listen for the signal to stop")]
    Signal(#[source] std::io::Error),
}
