//! The keyboard for names.

use crate::settings::Keyboard;

/// The signs of the slider, of which five are in view (NSY-047).
const SLIDER: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
/// Keys of the slider in view.
const IN_VIEW: usize = 5;

/// The keys in view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeySet {
    /// What the set is called. On the slider that is all of its signs, of which the bar marks
    /// those in view.
    pub name: &'static str,
    /// The keys. The blank has a key of its own beside them; that is assumed.
    pub keys: &'static str,
}

impl Keyboard {
    /// The sets of keys between which a sweep to the side changes (NSY-046).
    const fn sets(self) -> &'static [KeySet] {
        const FIGURES: KeySet = KeySet {
            name: "123",
            keys: "1234567890",
        };
        match self {
            Self::Abc => &[
                KeySet {
                    name: "A-M",
                    keys: "ABCDEFGHIJKLM",
                },
                KeySet {
                    name: "N-Z",
                    keys: "NOPQRSTUVWXYZ",
                },
                FIGURES,
            ],
            Self::Qwerty => &[
                KeySet {
                    name: "ABC",
                    keys: "QWERTYUIOPASDFGHJKLZXCVBNM",
                },
                FIGURES,
            ],
            Self::Slider => &[],
        }
    }

    /// The last place a sweep can lead to.
    const fn last(self) -> usize {
        match self {
            Self::Slider => SLIDER.len() - IN_VIEW,
            Self::Abc | Self::Qwerty => self.sets().len() - 1,
        }
    }

    /// The place `by` further on; it stops at the ends. On the slider that is so many signs.
    pub(crate) fn swept(self, place: usize, by: i32) -> usize {
        let far = by.unsigned_abs() as usize;
        let swept = if by < 0 {
            place.saturating_sub(far)
        } else {
            place.saturating_add(far)
        };
        swept.min(self.last())
    }

    /// The keys in view at `place`.
    pub(crate) fn keys(self, place: usize) -> KeySet {
        let place = place.min(self.last());
        self.sets().get(place).copied().unwrap_or(KeySet {
            name: SLIDER,
            keys: SLIDER
                .get(place..place.saturating_add(IN_VIEW))
                .unwrap_or(SLIDER),
        })
    }
}
