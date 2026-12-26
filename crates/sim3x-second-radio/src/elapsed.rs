//! Time that goes by in steps.

/// The time of a step that counts: one that is negative or not finite is none.
pub(crate) fn counted(step_s: f64) -> f64 {
    if step_s.is_finite() && step_s > 0.0 {
        step_s
    } else {
        0.0
    }
}

/// A time that is counted while something lasts, and is over at its limit.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Lasting(Option<f64>);

impl Lasting {
    /// It begins, or begins again.
    pub(crate) const fn begin(&mut self) {
        self.0 = Some(0.0);
    }

    /// It ends at once.
    pub(crate) const fn end(&mut self) {
        self.0 = None;
    }

    /// Whether it lasts.
    pub(crate) const fn is_on(self) -> bool {
        self.0.is_some()
    }

    /// `step_s` go by; it is over after `limit_s`.
    pub(crate) fn pass(&mut self, step_s: f64, limit_s: f64) {
        self.0 = self
            .0
            .map(|for_s| for_s + step_s)
            .filter(|for_s| *for_s < limit_s);
    }
}
