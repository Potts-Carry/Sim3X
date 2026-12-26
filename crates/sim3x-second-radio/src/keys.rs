//! The keys, and how long each has been held.

use sim3x_tuning::Press;

use crate::action::Key;

/// Every key.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Keys {
    upper: Press,
    lower: Press,
    transfer: Press,
    menu: Press,
    monitor: Press,
    small: Press,
    double: Press,
}

impl Keys {
    pub(crate) const fn get(&self, key: Key) -> Press {
        match key {
            Key::UpperSoft => self.upper,
            Key::LowerSoft => self.lower,
            Key::Transfer => self.transfer,
            Key::Menu => self.menu,
            Key::Monitor => self.monitor,
            Key::SmallKnob => self.small,
            Key::DoubleKnob => self.double,
        }
    }

    const fn place(&mut self, key: Key) -> &mut Press {
        match key {
            Key::UpperSoft => &mut self.upper,
            Key::LowerSoft => &mut self.lower,
            Key::Transfer => &mut self.transfer,
            Key::Menu => &mut self.menu,
            Key::Monitor => &mut self.monitor,
            Key::SmallKnob => &mut self.small,
            Key::DoubleKnob => &mut self.double,
        }
    }

    pub(crate) const fn set(&mut self, key: Key, press: Press) {
        *self.place(key) = press;
    }

    /// Whether `key` is down and still waits for what becomes of it.
    pub(crate) const fn waits(&self, key: Key) -> bool {
        self.get(key).waits()
    }

    /// `key` was held for `step_s` more. Whether it is down for `limit_s` now: then it is spent.
    pub(crate) fn is_held(&mut self, key: Key, step_s: f64, limit_s: f64) -> bool {
        self.place(key).is_held(step_s, limit_s)
    }
}
