//! The way of the simulated air from a plugin inside a simulator to a program beside it.
//!
//! Some simulators tell only a plugin what the air is like away from the aircraft. The program
//! that wants to know [asks](Asker) for a point, and the plugin [tells](Teller) of the air
//! there. Both speak plain numbers in SI units, and neither knows what the other does with them.
//!
//! The simulator's frame never waits. The plugin looks for a question without waiting for one,
//! and is given no more than one in a tenth of a second, however many come. A question and its
//! answer are one datagram each on this computer alone; what is lost is not sent again, and what
//! is damaged or makes no sense is no answer.

mod air;
mod asker;
mod teller;
mod wire;

pub use air::{Air, CLOUDS, Cloud, Point, WINDS, Wind};
pub use asker::{Answer, Asker};
pub use teller::{Question, Teller};

/// The port of this computer where the plugin waits for questions.
pub const DEFAULT_PORT: u16 = 46_431;
