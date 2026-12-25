//! Short names, kept in place.

use sim3x_lines::Refused;

/// Up to `N` visible ASCII signs, with blanks between them. The places behind the last are
/// zero, so that equal names are equal values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Text<const N: usize> {
    signs: [u8; N],
    count: usize,
}

impl<const N: usize> Text<N> {
    /// No signs at all.
    pub const EMPTY: Self = Self {
        signs: [0; N],
        count: 0,
    };

    /// The name `text`.
    ///
    /// # Errors
    ///
    /// Returns [`Refused::ValueOutOfRange`] if it is too long or has any other sign.
    pub fn new(text: &str) -> Result<Self, Refused> {
        let mut signs = [0; N];
        let count = text.len();
        let places = signs.get_mut(..count).ok_or(Refused::ValueOutOfRange)?;
        if !text
            .bytes()
            .all(|sign| sign == b' ' || sign.is_ascii_graphic())
        {
            return Err(Refused::ValueOutOfRange);
        }
        places.copy_from_slice(text.as_bytes());
        Ok(Self { signs, count })
    }

    /// Its signs.
    pub fn as_str(&self) -> &str {
        let signs = self.signs.get(..self.count).unwrap_or_default();
        str::from_utf8(signs).unwrap_or_default()
    }

    /// Whether it has none.
    pub const fn is_empty(&self) -> bool {
        self.count == 0
    }
}
