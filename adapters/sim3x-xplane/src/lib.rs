//! The Sim3X flight deck in an aircraft that X-Plane 12 flies.
//!
//! X-Plane is spoken to through the UDP interface it always has, with no change of its settings.
//! Only the buttons on the yoke need the plugin, for X-Plane has no dataref for them. It is [asked](requests) for some hundred datarefs, and then sends all of
//! them in one datagram a frame: a [`Record`] is one datagram, so everything in it is of the
//! same moment. [`Sensing`] turns it into what the avionics' own sensors would give.
//!
//! Back go the radios and the altimeter setting ([`Settings`]), and the autopilot's servos
//! ([`Servos`]). Those work beside the yoke, as in the aircraft: X-Plane adds what they hold to
//! what the pilot does, and with [`Controls::release`] it takes nothing from them any more.
//!
//! What X-Plane does not have it sends as zero, without a word. A dataref that an aircraft
//! lacks can therefore not be told from one that reads nothing.

mod datarefs;
mod error;
mod record;
mod sensing;
mod servos;
mod settings;
#[cfg(test)]
mod tests;
mod wire;

pub use error::RecordError;
pub use record::{Pressed, Record, requests, silences};
pub use sensing::Sensing;
pub use servos::{Controls, Servos};
pub use settings::Settings;
