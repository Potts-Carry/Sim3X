//! The small window with the nearest airports: a finger scrolls it, and a touch opens the one
//! it is on.

use sim_glass::{PageCaps, Rect, Theme, Ui, pt};

use super::super::View;
use super::super::act::{Act, ListId, PointFor};
use super::super::forms;
use super::super::page;
use super::super::style::bold;

/// The nearest airports. A touch opens the one it is on.
pub(super) fn airports(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, id: ListId, area: Rect) {
    let airports = &view.cache.airports;
    if airports.is_empty() {
        forms::nothing(ui, area, "None Within 200 NM");
        return;
    }
    let place = (id, area, 40.0);
    forms::list(ui, view.state, place, airports.len(), |ui, index, cell| {
        let Some(airport) = airports.get(index) else {
            return;
        };
        let point = &airport.point;
        let y = cell.centre().y;
        ui.canvas.text(
            pt(cell.x + 8.0, y),
            bold(PageCaps::ROW, Theme::CYAN).left(),
            &point.ident,
        );
        page::figures(ui, view, cell, point.at, [0.52, 0.76, 1.0]);
        let feet = point
            .longest_runway_ft
            .map_or_else(String::new, |ft| format!("{ft:.0}"));
        ui.canvas.text(
            pt(cell.right() - 6.0, y),
            bold(PageCaps::ROW, Theme::WHITE).right(),
            &feet,
        );
        ui.hit(cell, Act::Take(PointFor::Look, Box::new(point.clone())));
    });
}
