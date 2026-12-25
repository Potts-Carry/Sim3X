//! Why the flight deck does not run beside the simulator.

use sim_glass_link::LinkError;
use sim3x_panel::StorageError;

/// Why the flight deck does not run beside the simulator. That the simulator is not there is
/// no reason: it is waited for.
#[derive(Debug, thiserror::Error)]
pub enum HostError {
    /// The panel cannot be shown on other devices.
    #[error("the panel cannot be shown")]
    Panel(#[from] LinkError),
    /// The memory and the card of the unit cannot be kept.
    #[error("the panel's memory and its card cannot be kept")]
    Storage(#[from] StorageError),
    /// This user has no place for what programs keep.
    #[error("there is no place for the panel's memory and its card; name a folder with --folder")]
    NoFolder,
    /// The program cannot be told to stop, and so could not keep the unit's memory.
    #[error("cannot listen for the signal to stop")]
    Signal(#[source] std::io::Error),
}
