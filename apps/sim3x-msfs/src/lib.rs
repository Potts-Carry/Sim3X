//! The Sim3X flight deck in an aircraft that Microsoft Flight Simulator flies.
//!
//! [`Host`] connects to the simulator's SimConnect port, steps the avionics on what its
//! aircraft's sensors would read, and moves the controls, the radios and the altimeter as the
//! panel asks. It draws nothing: the panel is shown and worked by `sim3x-display`, on this
//! computer or on a tablet beside it. Nothing has to be installed in the simulator, which may
//! be started and closed at any time.

mod aircraft;
mod arguments;
mod error;
mod host;
mod line;
mod simulator;
#[cfg(test)]
mod stand_in;

pub use arguments::{Arguments, command};
pub use error::HostError;
pub use host::Host;
pub use sim3x_beside::Stepped;
