//! Time that is counted in steps, and compared with a limit.

/// `for_s` and a step of `step_s` more. A step that is negative or not finite adds
/// nothing (assumed).
pub(crate) fn later(for_s: f64, step_s: f64) -> f64 {
    if step_s.is_finite() && step_s > 0.0 {
        for_s + step_s
    } else {
        for_s
    }
}

/// Whether `for_s` has reached the limit. One that is not finite is never reached.
pub(crate) fn has_reached(for_s: f64, limit_s: f64) -> bool {
    limit_s.is_finite() && for_s >= limit_s
}

/// Whether `for_s` is still short of the limit. Nothing is short of one that is not finite.
pub(crate) fn is_within(for_s: f64, limit_s: f64) -> bool {
    limit_s.is_finite() && for_s < limit_s
}
