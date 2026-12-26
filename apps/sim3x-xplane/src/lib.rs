//! The Sim3X flight deck in an aircraft that X-Plane 12 flies.
//!
//! [`Host`] asks X-Plane for its datarefs over UDP, steps the avionics on them and sends back
//! what the autopilot, the trim switch and the radios do. X-Plane needs no plugin and no
//! setting for it, except for the weather by data link: of that X-Plane tells only a plugin. It
//! draws nothing: the panel is shown and worked by `sim3x-display`, on this computer or on a
//! tablet beside it.
//!
//! The servos are taken off the controls when the autopilot disconnects, in a pause, and when
//! the program is stopped. If it is killed, what they held stays in X-Plane, beside the
//! pilot's yoke, until the program is started again: that takes them off first.

mod air;
mod aircraft;
mod arguments;
mod error;
mod host;
mod link;
#[cfg(test)]
mod stand_in;
mod standstill;

pub use arguments::{Arguments, command};
pub use error::HostError;
pub use host::Host;
pub use sim3x_beside::Stepped;
