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
/// The volume knob is held about so long for the emergency frequency (NCM-012).
pub(crate) const EMERGENCY_HOLD_S: f64 = 2.0;
/// The small knob is held so long to exchange the frequencies. Assumed (NTN-011).
pub(crate) const SWAP_HOLD_S: f64 = 0.5;
/// The receiver for navigation gives the knobs back after so long (NTN-004).
pub(crate) const NAV_IN_USE_S: f64 = 30.0;
/// A standby window that was selected stays highlighted so long. Assumed: the guide says only
/// "briefly" (NTN-006).
pub(crate) const HIGHLIGHT_S: f64 = 2.0;
/// The volume stays on the screen so long after the last change. Assumed (NCM-005).
pub(crate) const VOLUME_S: f64 = 3.0;
/// The name of a station is known after so long, about what it takes to send it once. Assumed
/// (NNV-003).
pub(crate) const IDENT_S: f64 = 5.0;
