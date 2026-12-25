//! The correction of the fuel flow sensor.

use sim_glass::{Align, ButtonLook, PageCaps, Rect, Theme, Ui, pt};

use super::super::View;
use super::super::act::{Act, Entry, NumberFor};
use super::super::forms::{self, GAP};
use super::super::style::bold;

/// Draws what the sensor counted beside what was really used, and its correction.
pub(super) fn draw(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, area: Rect) {
    let engine = &view.suite.engine;
    let written =
        |gal: Option<f64>| gal.map_or_else(|| "___".to_owned(), |gal| format!("{gal:.1}"));
    let estimated = engine.fuel_estimated();
    let flow = engine.flow_gph(&view.suite.sensed.engine);
    let typed = |what| Act::Enter(Entry::Number(what));
    let used = forms::group(ui, half(area, 0), "Fuel Used");
    let place = pt(used.centre().x, used.y + 18.0);
    ui.canvas
        .text(place, bold(PageCaps::LABEL, Theme::WHITE), "Estimated");
    figure(ui, used, &written(estimated), "gal");
    let look = ButtonLook::default().enabled(estimated.is_some_and(|gal| gal > 0.0));
    let actual = format!("{} gal", written(engine.fuel_used()));
    let button = foot(used);
    ui.setting(
        button,
        "Actual",
        &actual,
        look,
        typed(NumberFor::ActualFuel),
    );

    let rate = forms::group(ui, half(area, 1), "Fuel Flow");
    figure(ui, rate, &written(flow), "gal/hr");
    let look = ButtonLook::default();
    let correction = format!("{:+.1}%", (engine.flow_factor - 1.0) * 100.0);
    let act = typed(NumberFor::FlowAdjustment);
    ui.setting(foot(rate), "Adjustment", &correction, look, act);
}

fn half(area: Rect, index: usize) -> Rect {
    area.cell([2, 1], [index, 0], GAP)
}

fn foot(group: Rect) -> Rect {
    let (_, button) = group.split_bottom(62.0);
    button
}

fn figure(ui: &mut Ui<'_, '_, Act>, group: Rect, value: &str, unit: &str) {
    let style = bold(PageCaps::VALUE, Theme::WHITE);
    ui.canvas.runs(
        pt(group.centre().x, group.y + 44.0),
        Align::Centre,
        &[(style, value), (style.sized(PageCaps::UNIT), unit)],
    );
}
