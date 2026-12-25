//! The aircraft while the satellites give no position.

use sim_glass::{Canvas, Lost, MapProjection, PageCaps, Rect, Theme};

use sim3x_avionics::Suite;

use super::super::super::style::bold;
use super::super::super::symbols;

/// Half the side of the square over the aircraft, pixels.
const HALF: f32 = 23.0;

/// The aircraft where it was last known to be, crossed out, with the name of what is
/// missing.
pub(super) fn draw(c: &mut Canvas<'_>, suite: &Suite, map: &MapProjection) {
    let Some(last) = suite.flight.last_fix else {
        return;
    };
    let at = map.project(last.at.lat_deg, last.at.lon_deg);
    if !map.rect.contains(at) {
        return;
    }
    let heading = suite.sensed.attitude.and_then(|a| a.heading_deg);
    let nose = heading.map_or(last.track_deg, |deg| deg + suite.flight.variation_deg);
    let square = Rect::centred(at, HALF * 2.0, HALF * 2.0);
    c.lost(square, Lost::ON_GROUND, |c| {
        symbols::ownship(c, at, map.screen_angle(nose), 18.0);
    });
    let style = bold(PageCaps::TITLE, Theme::YELLOW);
    c.rimmed_text(at, style, (1.5, Theme::BLACK), "GPS");
}
