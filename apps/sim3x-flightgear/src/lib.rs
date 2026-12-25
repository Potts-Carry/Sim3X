//! The Sim3X flight deck in an aircraft that FlightGear flies.
//!
//! [`Host`] receives FlightGear's properties over UDP, steps the avionics on them and sends
//! back what the autopilot, the trim switch and the radios do. It draws nothing: the panel
//! is shown and worked by `sim3x-display`, on this computer or on a tablet beside it.
//! [`install_blocking`] writes the files FlightGear needs for its part, and tells how to
//! start it.

mod aircraft;
mod arguments;
mod error;
mod host;
mod install;
mod lines;
#[cfg(test)]
mod stand_in;

pub use arguments::{Arguments, command};
pub use error::HostError;
pub use host::Host;
pub use install::{command_line, install_blocking};
pub use sim3x_beside::Stepped;
