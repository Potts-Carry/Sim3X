//! How a pilot answers the alerts.

use serde::{Deserialize, Serialize};

/// Answers the alerts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AlertCommand {
    /// Acknowledges the crew alerts.
    Acknowledge,
    /// The messages have been looked at.
    SeeMessages,
    /// Puts away the voice and the window of the terrain alert.
    SilenceTerrain,
    /// Puts away the window of the traffic alerts.
    SilenceTraffic,
}
