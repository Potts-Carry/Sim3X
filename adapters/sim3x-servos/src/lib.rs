//! The autopilot's servos: the attitude the flight director asks for, flown with the
//! ailerons, the elevator and the elevator trim of whatever simulator has the aircraft.
//!
//! [`Servos`] works in one set of signs, which is that of the avionics: right and nose up are
//! positive. An adapter turns the signs of its simulator into these and back, and gives the
//! [`Gains`] that suit the aircraft and its controls.

mod law;
#[cfg(test)]
mod tests;

pub use law::{Controls, Gains, Servos};
