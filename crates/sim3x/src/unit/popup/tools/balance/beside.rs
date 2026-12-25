//! The stations beside the graph: where each is, and a button with its name and its load.

use sim_glass::{ButtonLook, PageCaps, Rect, Rgba8, Theme, Ui, pt};

use super::super::super::super::View;
use super::super::super::super::act::{Act, ListId};
use super::super::super::super::forms;
use super::super::super::super::style::bold;
use super::{Carried, Scale};

/// Height of a station.
const TALL: f32 = 72.0;

/// The empty aircraft, then every station.
pub(super) fn stations(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, area: Rect, fuel_gal: f64) {
    let suite = view.suite;
    let layout = &suite.aircraft.mass;
    let scale = Scale::new(suite);
    let place = (ListId::Popup, area, TALL);
    let count = layout.stations.len() + 1;
    let placed = |arm_in: f64, lb: f64| {
        let mut told = vec![format!("Arm {arm_in:+.1}")];
        if suite.load.by_moment {
            told.push(format!("Moment {}", scale.moment(lb * arm_in)));
        }
        told
    };
    forms::list(ui, view.state, place, count, |ui, line, cell| {
        let cell = cell.inset(2.0);
        ui.canvas.frame(cell, 1.0, Theme::RULE);
        let button = Rect::new(cell.right() - 190.0, cell.y + 5.0, 184.0, cell.h - 10.0);
        let Some(index) = line.checked_sub(1) else {
            told(
                ui,
                cell,
                Theme::WHITE,
                &placed(layout.empty_arm_in, layout.empty_lb),
            );
            let weight = scale.weight(layout.empty_lb);
            named(ui, button, "Aircraft Empty", (&weight, Theme::WHITE));
            return;
        };
        let Some(station) = layout.stations.get(index) else {
            return;
        };
        let carried = Carried::at(suite, index, station, fuel_gal);
        let [ink, value] = if station.holds(carried.lb) {
            [Theme::WHITE, Theme::CYAN]
        } else {
            [Theme::YELLOW; 2]
        };
        let mut lines = placed(station.arm_in, carried.lb);
        lines.push(format!("Max {}", carried.most));
        told(ui, cell, ink, &lines);
        ui.button_body(button, ButtonLook::default());
        named(ui, button, &station.name, (&carried.held, value));
        ui.hit(button, Act::Enter(carried.entry));
    });
}

fn told(ui: &mut Ui<'_, '_, Act>, cell: Rect, ink: Rgba8, lines: &[String]) {
    const APART: f32 = 19.0;
    let first = cell.centre().y - (lines.len() as f32 - 1.0) * APART / 2.0;
    for (row, line) in lines.iter().enumerate() {
        let at = pt(cell.x + 10.0, first + row as f32 * APART);
        ui.canvas.text(at, bold(PageCaps::LABEL, ink).left(), line);
    }
}

/// A name over a value.
fn named(ui: &mut Ui<'_, '_, Act>, area: Rect, name: &str, (value, ink): (&str, Rgba8)) {
    let middle = area.centre();
    let style = bold(PageCaps::LABEL, Theme::WHITE);
    ui.canvas
        .text_fitted(pt(middle.x, middle.y - 12.0), style, area.w - 10.0, name);
    let at = pt(middle.x, middle.y + 13.0);
    ui.canvas.text(at, style.coloured(ink), value);
}
