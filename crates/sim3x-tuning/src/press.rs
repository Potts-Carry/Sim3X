//! A key that does something else when it is held.

#[cfg(test)]
mod tests;

/// A key as a unit follows it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Press {
    /// It is up.
    #[default]
    Up,
    /// It is down and may still do something, held or let go.
    Down {
        /// The time since it went down, seconds.
        for_s: f64,
    },
    /// It is down, and does nothing more before it was let go: it has done what it was for.
    Spent,
}

impl Press {
    /// Whether it is down and still waits for what becomes of it.
    pub const fn waits(self) -> bool {
        matches!(self, Self::Down { .. })
    }

    /// It was held for `step_s` more. Whether it is down for `limit_s` now: then it is spent.
    pub fn is_held(&mut self, step_s: f64, limit_s: f64) -> bool {
        let Self::Down { for_s } = *self else {
            return false;
        };
        let for_s = for_s + step_s;
        let is_over = for_s >= limit_s;
        *self = if is_over {
            Self::Spent
        } else {
            Self::Down { for_s }
        };
        is_over
    }
}
