//! The settings a unit starts with.

use crate::suite::settings::{DisplaySetup, GMeterView, Settings};

/// The settings a unit starts with: the light, the traffic alerts and the common altimeter
/// setting are as when it was new, whatever they were, and the accelerometer has given the
/// compass its place back.
pub(super) fn started(kept: Settings) -> Settings {
    let mut settings = kept;
    settings.display.backlight = DisplaySetup::default().backlight;
    settings.hazards.traffic.alerts = true;
    settings.pfd.baro_sync = true;
    if settings.pfd.g_meter == GMeterView::On {
        settings.pfd.g_meter = GMeterView::Auto;
    }
    settings
}
