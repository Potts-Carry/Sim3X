//! What the display asks of the radios and the transponder.

#[cfg(test)]
mod tests;

use crate::{Code, ComChannel, FlightId, NavChannel, Refused, TransponderMode, UnitId, Volume};

/// Which of the two radios. Each has a part for speech and one for navigation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Radio {
    /// The one in the navigator.
    First,
    /// The second radio.
    Second,
}

impl Radio {
    /// The radio with this `number`, counted from zero.
    ///
    /// # Errors
    ///
    /// Returns [`Refused::NoSuchRadio`] from two on.
    pub const fn numbered(number: u8) -> Result<Self, Refused> {
        match number {
            0 => Ok(Self::First),
            1 => Ok(Self::Second),
            _ => Err(Refused::NoSuchRadio),
        }
    }

    /// The unit it is in.
    pub const fn unit(self) -> UnitId {
        match self {
            Self::First => UnitId::Navigator,
            Self::Second => UnitId::SecondRadio,
        }
    }
}

/// Something asked of a radio or of the transponder. It is done whole or not at all.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RadioRequest {
    /// Works a communication radio.
    Com(Radio, ComRequest),
    /// Works a navigation receiver.
    Nav(Radio, NavRequest),
    /// Works the transponder.
    Transponder(TransponderRequest),
}

impl RadioRequest {
    /// The unit that has to do it.
    pub const fn unit(&self) -> UnitId {
        match self {
            Self::Com(radio, _) | Self::Nav(radio, _) => radio.unit(),
            Self::Transponder(_) => UnitId::Transponder,
        }
    }
}

/// Something asked of a communication radio.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ComRequest {
    /// Exchanges the active and the standby channel.
    Swap,
    /// Tunes the standby.
    Standby(ComChannel),
    /// Makes this the active channel, and the one that was active the standby.
    Active(ComChannel),
    /// Sets the volume.
    Volume(Volume),
    /// Opens the squelch, or leaves it to the radio.
    Squelch(bool),
    /// Listens to the standby as well, or no longer.
    Monitor(bool),
}

/// Something asked of a navigation receiver, which has neither squelch nor monitor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum NavRequest {
    /// Exchanges the active and the standby channel.
    Swap,
    /// Tunes the standby.
    Standby(NavChannel),
    /// Makes this the active channel, and the one that was active the standby.
    Active(NavChannel),
    /// Sets the volume.
    Volume(Volume),
}

/// Something asked of the transponder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransponderRequest {
    /// Selects a code.
    Code(Code),
    /// Selects the code for flight under visual rules, or the one before it when it is on that
    /// already.
    VisualCode,
    /// Changes the mode.
    Mode(TransponderMode),
    /// Sends the identification pulse.
    Ident,
    /// Sets the flight identification. An empty one takes it away.
    FlightId(FlightId),
    /// Lets positions be broadcast, or not.
    Broadcast(bool),
}
