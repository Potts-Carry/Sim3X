//! The switch on the yoke that disconnects the autopilot.

use serde::{Deserialize, Serialize};

use super::{Failure, Failures};
use crate::command::Command;
use crate::sensed::Yoke;
use crate::suite::afcs::AfcsKey;

/// How the switch that disconnects the autopilot fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DisconnectFailure {
    /// It is shorted, and reads as pressed.
    Shorted,
    /// Pressing it does nothing.
    Dead,
}

impl Failures {
    /// What comes through of the buttons the `hands` hold on the yoke, once the avionics have
    /// been on for `uptime_s` seconds. The servos are wired to them past the display.
    #[must_use]
    pub fn yoke(&self, hands: Yoke, uptime_s: f64) -> Yoke {
        Yoke {
            disconnect: self.disconnects(hands.disconnect, uptime_s),
            ..hands
        }
    }

    /// Whether a `command` of the crew reaches the avionics. A press of the disconnect button
    /// goes through its switch, and nobody can press one that reads as pressed.
    #[must_use]
    pub fn lets_through(&self, command: &Command, uptime_s: f64) -> bool {
        let presses = matches!(command, Command::Afcs(AfcsKey::Disconnect));
        let mut failed = self.failed(uptime_s);
        !(presses && failed.any(|failure| matches!(failure, Failure::DisconnectSwitch(_))))
    }

    /// What the switch gives while it is `held` or not. A short passes a contact that is dead.
    pub(super) fn disconnects(&self, held: bool, uptime_s: f64) -> bool {
        let fails = |how| {
            let mut failed = self.failed(uptime_s);
            failed.any(|failure| failure == Failure::DisconnectSwitch(how))
        };
        fails(DisconnectFailure::Shorted) || (held && !fails(DisconnectFailure::Dead))
    }
}
