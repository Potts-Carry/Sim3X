//! What the flight deck may use of the computer it runs on.

#[cfg(not(target_arch = "wasm32"))]
mod given;

#[cfg(not(target_arch = "wasm32"))]
use std::net::SocketAddr;
#[cfg(not(target_arch = "wasm32"))]
use std::path::PathBuf;

#[cfg(not(target_arch = "wasm32"))]
pub use given::OptionsError;

use sim3x_avionics::sensed::failures::PlannedFailure;

/// The command-line option with the name of something aboard that fails.
pub const FAULT_OPTION: &str = "--fault";

/// What the flight deck may use of the computer it runs on. By default it has nothing: it
/// is silent, forgets, and knows the airports built in.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Options {
    /// The directories navigation data and charts are read from, the most trusted first.
    #[cfg(not(target_arch = "wasm32"))]
    pub data: Vec<PathBuf>,
    /// What it remembers from one flight to the next.
    pub keeps: Keeps,
    /// Where other devices reach the panel while its aircraft is flown.
    #[cfg(not(target_arch = "wasm32"))]
    pub link: Option<SocketAddr>,
    /// How loud its voices and tones are, from zero to one.
    pub volume: f32,
    /// What fails, each so many seconds after the flight deck comes on in a flight.
    pub failures: Vec<PlannedFailure>,
}

/// What the flight deck remembers from one flight to the next.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Keeps {
    /// Nothing: every flight begins with a new unit, and can be repeated.
    #[default]
    Nothing,
    /// Everything a unit keeps without power, until the program ends.
    WhileRunning,
    /// The same from one run of the program to the next, in this folder, with the card in
    /// its slot.
    #[cfg(not(target_arch = "wasm32"))]
    In(PathBuf),
}

impl Options {
    /// What it has in a page: no disk and no network of its own, but a memory between
    /// flights, and a voice.
    #[cfg(target_arch = "wasm32")]
    #[must_use]
    pub fn of_a_page() -> Self {
        Self {
            keeps: Keeps::WhileRunning,
            volume: 1.0,
            ..Self::default()
        }
    }
}
