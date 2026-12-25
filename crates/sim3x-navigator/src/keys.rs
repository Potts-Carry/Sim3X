//! The keys, and how long each has been held.

use crate::action::Key;
use crate::times::STUCK_S;

/// A key as the unit follows it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
enum Press {
    /// It is up.
    #[default]
    Up,
    /// It is down.
    Down {
        /// The time since it went down, or since power came, seconds.
        for_s: f64,
        /// It has done what it was for, or was down before power came. It does nothing more
        /// until it was let go.
        is_spent: bool,
    },
}

/// Every key.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Keys {
    home: Press,
    direct_to: Press,
    volume: Press,
    small: Press,
}

impl Keys {
    const fn get(&self, key: Key) -> Press {
        match key {
            Key::Home => self.home,
            Key::DirectTo => self.direct_to,
            Key::VolumeKnob => self.volume,
            Key::SmallKnob => self.small,
        }
    }

    const fn place(&mut self, key: Key) -> &mut Press {
        match key {
            Key::Home => &mut self.home,
            Key::DirectTo => &mut self.direct_to,
            Key::VolumeKnob => &mut self.volume,
            Key::SmallKnob => &mut self.small,
        }
    }

    const fn all(&mut self) -> [&mut Press; 4] {
        [
            &mut self.home,
            &mut self.direct_to,
            &mut self.volume,
            &mut self.small,
        ]
    }

    /// `key` goes down. One that is down already stays as it is.
    pub(crate) fn press(&mut self, key: Key, has_power: bool) {
        let press = self.place(key);
        if *press == Press::Up {
            *press = Press::Down {
                for_s: 0.0,
                is_spent: !has_power,
            };
        }
    }

    /// `key` is let go. Whether that was a brief press, which has not done anything yet.
    pub(crate) const fn let_go(&mut self, key: Key) -> bool {
        let was_brief = matches!(
            self.get(key),
            Press::Down {
                is_spent: false,
                ..
            }
        );
        *self.place(key) = Press::Up;
        was_brief
    }

    pub(crate) const fn is_down(&self, key: Key) -> bool {
        matches!(self.get(key), Press::Down { .. })
    }

    /// `step_s` go by.
    pub(crate) fn pass(&mut self, step_s: f64) {
        for press in self.all() {
            if let Press::Down { for_s, .. } = press {
                *for_s += step_s;
            }
        }
    }

    /// Whether `key` has now been held for `limit_s` and has not done anything yet. It has
    /// then.
    pub(crate) fn takes_hold(&mut self, key: Key, limit_s: f64) -> bool {
        match self.place(key) {
            Press::Down { for_s, is_spent } if !*is_spent && *for_s >= limit_s => {
                *is_spent = true;
                true
            }
            _ => false,
        }
    }

    /// A key that is held too long is ignored until it is let go (NFL-008 to NFL-012).
    pub(crate) fn is_stuck(&self, key: Key) -> bool {
        matches!(self.get(key), Press::Down { for_s, .. } if for_s >= STUCK_S)
    }

    /// Keys that are stuck do nothing more.
    pub(crate) fn ignore_stuck(&mut self) {
        for press in self.all() {
            if let Press::Down { for_s, is_spent } = press {
                *is_spent |= *for_s >= STUCK_S;
            }
        }
    }

    /// The same keys without power: those that are down have to be let go first, and their
    /// time begins anew.
    pub(crate) fn lose_power(&mut self) {
        for press in self.all() {
            if let Press::Down { for_s, is_spent } = press {
                *for_s = 0.0;
                *is_spent = true;
            }
        }
    }
}
