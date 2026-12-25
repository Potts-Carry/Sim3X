//! Short names, kept in place.

#[cfg(test)]
mod tests;

use crate::Refused;

/// Signs a name has at most.
const MOST: usize = 8;

/// Up to [`MOST`] ASCII signs. The places behind the last are zero, so that equal names are
/// equal values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Letters {
    signs: [u8; MOST],
    count: usize,
}

impl Letters {
    /// `text`, if it is short enough and `takes` every sign of it.
    fn new(text: &str, takes: fn(&u8) -> bool) -> Result<Self, Refused> {
        let mut signs = [0; MOST];
        let count = text.len();
        let places = signs.get_mut(..count).ok_or(Refused::ValueOutOfRange)?;
        if !text.as_bytes().iter().all(takes) {
            return Err(Refused::ValueOutOfRange);
        }
        places.copy_from_slice(text.as_bytes());
        Ok(Self { signs, count })
    }

    fn as_str(&self) -> &str {
        let signs = self.signs.get(..self.count).unwrap_or_default();
        str::from_utf8(signs).unwrap_or_default()
    }
}

/// The name an aircraft goes by on the air: up to eight capital letters and figures. An empty
/// one says that none is set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FlightId(Letters);

impl FlightId {
    /// The flight identification `id`.
    ///
    /// # Errors
    ///
    /// Returns [`Refused::ValueOutOfRange`] if it is too long or has any other sign.
    pub fn new(id: &str) -> Result<Self, Refused> {
        let is_sendable = |sign: &u8| sign.is_ascii_uppercase() || sign.is_ascii_digit();
        Letters::new(id, is_sendable).map(Self)
    }

    /// Its letters and figures.
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }

    /// Whether none is set.
    pub const fn is_empty(&self) -> bool {
        self.0.count == 0
    }
}

/// The name a navigation station sends of itself: one to eight visible ASCII signs. A station
/// whose name is not known has none, not an empty one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct StationIdent(Letters);

impl StationIdent {
    /// The name `ident`.
    ///
    /// # Errors
    ///
    /// Returns [`Refused::ValueOutOfRange`] if it is empty, too long or has any other sign.
    pub fn new(ident: &str) -> Result<Self, Refused> {
        if ident.is_empty() {
            return Err(Refused::ValueOutOfRange);
        }
        Letters::new(ident, u8::is_ascii_graphic).map(Self)
    }

    /// Its signs.
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}
