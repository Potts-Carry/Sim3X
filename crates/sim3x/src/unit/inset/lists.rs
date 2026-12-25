//! The small windows that are lists: a finger scrolls them, and a touch opens what it is on.

use sim_glass::{Align, PageCaps, Rect, Theme, Ui, pt};

use sim3x_avionics::suite::fms::PlanLeg;

use super::super::View;
use super::super::act::{Act, ListId, Page, PointFor};
use super::super::fields::enroute;
use super::super::forms;
use super::super::leg_name::leg_name;
use super::super::page;
use super::super::style::{bold, distance};

/// The legs ahead in the plan: identifier, distance and time. A touch opens the plan.
pub(super) fn plan(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, id: ListId, area: Rect) {
    let suite = view.suite;
    let speed = suite.sensed.gps.map_or(0.0, |fix| fix.ground_speed_kt);
    let legs = suite.fms.ahead();
    let direct = suite.fms.leg.iter().map(|leg| &leg.to);
    let direct = direct.filter(|_| legs.is_empty());
    let shown: Vec<&PlanLeg> = legs.iter().chain(direct).collect();
    if shown.is_empty() {
        forms::nothing(ui, area, "No Flight Plan");
        return;
    }
    let mut sums = suite.fms.cumulative(speed);
    if let (true, Some(guidance)) = (sums.is_empty(), suite.fms.guidance) {
        sums.push(guidance.distance_nm.map(|nm| (nm, guidance.ete_s)));
    }
    let rows: Vec<_> = shown.into_iter().zip(sums).collect();
    let place = (id, area, 30.0);
    forms::list(ui, view.state, place, rows.len(), |ui, index, cell| {
        let Some((leg, sum)) = rows.get(index) else {
            return;
        };
        let colour = if index == 0 {
            Theme::MAGENTA
        } else {
            Theme::WHITE
        };
        let y = cell.centre().y;
        let style = bold(PageCaps::ROW, colour);
        ui.canvas.text(
            pt(cell.x + 8.0, y),
            style.left(),
            &leg_name(suite, leg.leg()),
        );
        let nm = sum.map_or_else(|| "__._".to_owned(), |(nm, _)| distance(nm));
        ui.canvas.runs(
            pt(cell.x + cell.w * 0.66, y),
            Align::Right,
            &[(style, &nm), (style.sized(PageCaps::UNIT), "NM")],
        );
        let time = sum.and_then(|(_, time)| time);
        let time = time.map_or_else(|| "__:__".to_owned(), enroute);
        ui.canvas
            .text(pt(cell.right() - 8.0, y), style.right(), &time);
    });
    // Dragging finds the list beneath, a touch the plan.
    ui.hit(area, Act::Show(Page::Plan));
}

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
