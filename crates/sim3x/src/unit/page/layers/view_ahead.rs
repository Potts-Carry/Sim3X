//! How much of the ground ahead the synthetic view shows.

use sim_glass::{Canvas, MapProjection, pt};

use super::super::super::View;
use super::super::super::detail::Shows;
use super::super::super::pfd;
use super::super::chart_frame::dashed;

/// Two dashed lines from the aircraft along the sides of the synthetic view, when the pilot
/// wants them and there is such a view.
pub(crate) fn view_ahead(c: &mut Canvas<'_>, view: &View<'_>, map: &MapProjection) {
    let suite = view.suite;
    // The flight instruments have the other half of the screen, as large as the map's.
    let instruments = pfd::Layout::new(map.rect);
    let wanted = suite.settings.map.field_of_view && pfd::synthetic(view, &instruments);
    let Some(fix) = suite.sensed.gps.filter(|_| wanted) else {
        return;
    };
    let Some(sides) = pfd::sides_of_view(suite, &instruments) else {
        return;
    };
    let ground = Shows::on(view, map).ground();
    let from = map.project(fix.at.lat_deg, fix.at.lon_deg);
    let far = map.rect.w.hypot(map.rect.h);
    for side in sides {
        let (sin, cos) = map.screen_angle(side).sin_cos();
        let to = pt(from.x + sin * far, from.y - cos * far);
        dashed(c, &[from, to], 3.4, ground.edge());
        dashed(c, &[from, to], 1.8, ground.ink());
    }
}
