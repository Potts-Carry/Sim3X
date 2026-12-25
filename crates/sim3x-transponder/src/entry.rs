//! A code that is being entered on the unit.

use sim3x_lines::Code;

/// The four places of a new code, filled from the first one on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct CodeEntry {
    places: [Option<u8>; 4],
}

impl CodeEntry {
    /// With `digit` in the next place.
    pub(crate) fn with(mut self, digit: u8) -> Self {
        if let Some(place) = self.places.iter_mut().find(|place| place.is_none()) {
            *place = Some(digit);
        }
        self
    }

    /// One place back. On the first place there is no entry any more.
    pub(crate) fn back(mut self) -> Option<Self> {
        let last = self.places.iter_mut().rev().find(|place| place.is_some())?;
        *last = None;
        Some(self)
    }

    /// The code, once all four places are filled.
    pub(crate) fn code(self) -> Option<Code> {
        let [Some(first), Some(second), Some(third), Some(fourth)] = self.places else {
            return None;
        };
        Code::from_digits([first, second, third, fourth]).ok()
    }

    /// The places, of which those that are not filled have none.
    pub(crate) const fn places(self) -> [Option<u8>; 4] {
        self.places
    }
}
