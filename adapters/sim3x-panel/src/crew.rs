//! What the crew does to the aircraft through the panel.

use serde::{Deserialize, Serialize};
use sim3x_avionics::command::Command;
use sim3x_avionics::sensed::Yoke;

/// What a hand on the panel asks of the aircraft.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum CrewAction {
    /// Something for the avionics.
    Command(Command),
    /// The buttons on the yoke are now held like this.
    Hold(Yoke),
    /// A part of a picture of the screen, for the card.
    Picture(PicturePart),
}

/// A part of a picture of the screen that a device sends to the unit's card.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PicturePart {
    /// More of the picture follows.
    pub goes_on: bool,
    /// The next bytes of its file.
    pub png: Vec<u8>,
}
