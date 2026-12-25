//! The times of the unit, seconds.

/// The test annunciations go so long after power came. Assumed: the guide only says that they
/// have gone within 30 s (NPW-002).
pub(crate) const TEST_S: f64 = 10.0;
/// The lights of the keys are on so long at the start. Assumed: the guide says only "for a
/// moment" (NPW-003).
pub(crate) const KEYS_LIT_S: f64 = 1.0;
/// HOME is held so long for its second meaning. Assumed (NUN-017).
pub(crate) const HOME_HOLD_S: f64 = 0.5;
/// A key or knob that is pressed so long is stuck (NFL-008, NFL-009, NFL-011, NFL-012).
pub(crate) const STUCK_S: f64 = 30.0;
/// Without enough satellites for more than this, navigation is lost (NGP-019).
pub(crate) const TOO_FEW_S: f64 = 5.0;
