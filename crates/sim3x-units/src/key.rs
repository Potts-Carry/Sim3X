//! A key of a unit.

#[cfg(test)]
mod tests;

/// What a unit remembers of one of its keys, to tell a press from a key that is held.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Key {
    was_down: bool,
    was_fed: bool,
}

impl Key {
    /// Follows the key, which `is_down` now, and says whether it was pressed: it went down
    /// while the unit had its supply. A key that is down when the supply comes, or the first
    /// time it is followed, is held and has to be let go before it can be pressed.
    ///
    /// A unit that is starting, or switched off by its own key, has its supply: what a press
    /// does then is for the unit to say.
    pub fn follow(&mut self, is_down: bool, is_fed: bool) -> bool {
        let before = *self;
        *self = Self {
            was_down: is_down,
            was_fed: is_fed,
        };
        is_down && !before.was_down && is_fed && before.was_fed
    }
}
