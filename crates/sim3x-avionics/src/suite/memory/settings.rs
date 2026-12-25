//! The settings a unit starts with.

use crate::suite::Suite;
use crate::suite::settings::{DisplaySetup, GMeterView, Settings};

impl Suite {
    pub(in crate::suite) fn recall_settings(&mut self, kept: Option<Settings>) {
        if let Some(settings) = kept {
            self.settings = started(settings);
        }
    }
}

/// The settings a unit starts with: the light, the traffic alerts and the common altimeter
/// setting are as when it was new, whatever they were, and the accelerometer has given the
/// compass its place back.
fn started(kept: Settings) -> Settings {
    let mut settings = kept;
    settings.display.backlight = DisplaySetup::default().backlight;
    settings.hazards.traffic.alerts = true;
    settings.pfd.baro_sync = true;
    if settings.pfd.g_meter == GMeterView::On {
        settings.pfd.g_meter = GMeterView::Auto;
    }
    settings
}
