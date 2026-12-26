//! The Sim3X flight deck beside a simulator that flies the aircraft.
//!
//! [`Host`] steps the avionics on what a [`Simulator`] tells of its aircraft, and has it do
//! what the autopilot, the trim switch and the radios do. It draws nothing: the panel is
//! shown and worked by `sim3x-display`, on the same computer or on a tablet beside it. The heights
//! of the ground are not the simulator's but come from public elevation tiles.
//!
//! What differs between simulators is in two traits. [`Equipment`] makes the readings of the
//! avionics' own sensors of a record, and moves the controls as the servos would.
//! [`Simulator`] is the connection that the records come by and the controls go by.

mod deck;
mod host;
mod receiver;
mod setup;
mod simulator;
mod terrain;

pub use deck::Deck;
pub use host::{Host, Stepped};
pub use receiver::{Answer, Place};
pub use setup::{Setup, Terrain, options};
pub use simulator::{ControlsOf, Equipment, Heard, PATIENCE, RecordOf, Simulator};
