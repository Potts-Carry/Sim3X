//! The Sim3X flight deck in an aircraft that Microsoft Flight Simulator flies.
//!
//! The simulator is spoken to in the bytes of SimConnect, its own protocol, without its
//! library: an [`Order`] is what goes to it, a [`Message`] what comes. A [`Session`] asks for
//! the simulation variables and tells the frames that are flown from those that are not;
//! it hears the buttons on the yoke too. [`sense`] turns such a [`Record`] into what the avionics' own sensors would give. Back go
//! the radios, the transponder and the altimeter setting ([`Settings`]), and the positions of
//! the controls while the autopilot has them or protection pushes ([`Servos`]).
//!
//! There is no connection in this crate, and nothing of the simulator's is in it.

mod error;
mod sensing;
mod servos;
mod session;
mod settings;
#[cfg(test)]
mod tests;
mod variables;
mod wire;
mod yoke;

pub use error::WireError;
pub use sensing::sense;
pub use servos::{Moved, Servos, Trims};
pub use session::{News, Session};
pub use settings::Settings;
pub use variables::Record;
pub use wire::{Data, Inbox, Message, Order};
