//! What a pilot asks of vertical navigation.

use serde::{Deserialize, Serialize};

use crate::suite::vnav::VnavProfile;

/// Works vertical navigation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum VnavCommand {
    /// Asks for a descent, or for none.
    Set(Option<VnavProfile>),
    /// Centres the path on the aircraft.
    Capture,
    /// Gives messages.
    Messages(bool),
}
