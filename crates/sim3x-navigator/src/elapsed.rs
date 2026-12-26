//! Time that goes by in steps.

/// The time of a step that counts: one that is negative or not finite is none.
pub(crate) fn counted(step_s: f64) -> f64 {
    if step_s.is_finite() && step_s > 0.0 {
        step_s
    } else {
        0.0
    }
}
