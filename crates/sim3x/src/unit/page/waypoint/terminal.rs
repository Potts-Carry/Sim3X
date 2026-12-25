//! The published charts of an airport's terminal procedures.

use sim_glass::{
    ButtonLook, Canvas, Chart, ChartView, GlassError, MapContent, MapProjection, MapView, Rect,
    Rgba8, Theme, Ui, pt,
};

use sim3x_avionics::earth::LatLon;
use sim3x_avionics::navdata::{NavPoint, PointKind, TerminalChart, TerminalChartKind as Kind};

use super::super::super::View;
use super::super::super::act::waypoint_tab::CHARTS;
use super::super::super::act::{Act, Choices, Popup, Tabs};
use super::super::super::forms;
use super::super::super::painter::Painter;
use super::super::super::state::ChartAct;
use super::super::super::style::bold;
use super::super::super::symbols;
use super::super::chart_frame::night;
use super::super::chart_frame::zoom_buttons;

/// Height of the button with the chart's name.
const NAME_H: f32 = 48.0;
/// Pixels round the world at the zoom the map engine counts from.
const WORLD_PX: f64 = 512.0;
/// How far ahead of the aircraft its nose is looked for on the chart, nautical miles.
const AHEAD_NM: f64 = 0.5;

/// What a list calls a chart.
fn title(chart: &TerminalChart) -> String {
    let kind = match chart.kind {
        Kind::Approach => "APR - ",
        Kind::Departure => "DP - ",
        Kind::Arrival => "STAR - ",
        Kind::AirportDiagram | Kind::Minimums => "",
    };
    format!("{kind}{}", chart.name)
}

fn charts<'a>(view: &View<'a>, point: &NavPoint) -> &'a [TerminalChart] {
    let detail = view.cache.detail(&point.ident);
    detail.map_or(&[], |detail| &detail.charts)
}

/// The chart that has the whole page, if one does.
pub(super) fn expanded<'a>(view: &View<'a>, point: Option<&NavPoint>) -> Option<&'a TerminalChart> {
    let look = &view.state.chart;
    let airport = point.filter(|point| point.kind == PointKind::Airport)?;
    let is_open =
        look.expanded && view.state.charts_drawn && view.state.tab(Tabs::Waypoint) == CHARTS;
    is_open.then(|| charts(view, airport).get(look.chosen))?
}

/// The airport's charts: the name of one over the chart itself.
pub(super) fn draw(
    p: &mut Painter<'_>,
    view: &View<'_>,
    area: Rect,
    point: &NavPoint,
) -> Result<(), GlassError> {
    let charts = charts(view, point);
    let Some(chart) = charts.get(view.state.chart.chosen) else {
        return p.scene(|ui| not_available(ui, area));
    };
    let (head, body) = area.split_top(NAME_H);
    p.scene(|ui| {
        ui.canvas.fill(head, Theme::PANEL);
        name(ui, head.inset(4.0), charts, view.state.chart.chosen);
    })?;
    if view.state.charts_drawn {
        page(p, view, body, chart)
    } else {
        p.scene(|ui| not_available(ui, body))
    }
}

fn not_available(ui: &mut Ui<'_, '_, Act>, area: Rect) {
    ui.canvas.fill(area, Theme::BLACK);
    let style = bold(17.0, Rgba8::rgb(166, 168, 172));
    ui.canvas.text(area.centre(), style, "Chart Not Available");
}

/// The button with the name of the chart, which opens the list of them.
fn name(ui: &mut Ui<'_, '_, Act>, cell: Rect, charts: &[TerminalChart], chosen: usize) {
    let option = |(index, chart)| {
        let choose = Act::Chart(ChartAct::Choose(index));
        (title(chart), Act::All(vec![choose, Act::Close]))
    };
    let list = Choices {
        title: "Charts".to_owned(),
        options: charts.iter().enumerate().map(option).collect(),
        chosen: Some(chosen),
    };
    let shown = charts.get(chosen).map(title).unwrap_or_default();
    let act = Act::Open(Popup::Choices(Box::new(list)));
    forms::drop_down(ui, cell, &shown, act);
}

/// The chart itself, as large as the crew has it.
pub(super) fn page(
    p: &mut Painter<'_>,
    view: &View<'_>,
    area: Rect,
    chart: &TerminalChart,
) -> Result<(), GlassError> {
    let [corner, far] = chart.corners;
    let across_deg = far.lon_deg - corner.lon_deg;
    let aspect = across_deg / (corner.lat_deg - far.lat_deg);
    let look = &view.state.chart;
    let (extent, [x, y]) = look.seen(aspect as f32, [area.w, area.h]);
    let [wide, high] = extent.page;
    let middle = area.centre();
    let sheet = Rect::new(middle.x - x * wide, middle.y - y * high, wide, high);
    // The pages of other airports lie beside this one, so nothing beyond it is drawn.
    let rect = shared(area, sheet);
    let at = rect.centre();
    let part = |at: f32, from: f32, size: f32| f64::from((at - from) / size);
    let [east, south] = [part(at.x, sheet.x, wide), part(at.y, sheet.y, high)];
    let projection = MapProjection {
        lat_deg: corner.lat_deg + (far.lat_deg - corner.lat_deg) * south,
        lon_deg: corner.lon_deg + across_deg * east,
        zoom: (f64::from(wide) * 360.0 / across_deg / WORLD_PX).log2(),
        up_true_deg: 0.0,
        rect,
    };
    p.map(MapView {
        id: "terminal".to_owned(),
        rect,
        content: MapContent::Chart(ChartView {
            projection,
            chart: Chart::Terminal,
            night: night(view.suite, view.suite.settings.display.chart_colours),
        }),
    });
    p.scene(|ui| {
        around(ui.canvas, area, rect);
        ui.hit(area, Act::Chart(ChartAct::Look(extent)));
        let mut shown = false;
        ui.clip(rect, |ui| {
            shown = aircraft(ui.canvas, view, chart, sheet);
        });
        if !shown {
            not_shown(ui.canvas, area);
        }
        let zoom = |steps| Act::Chart(ChartAct::Zoom(steps));
        zoom_buttons(ui, area, [zoom(1), zoom(-1)]);
        expand_button(ui, area, look.expanded);
    })
}

/// What `a` and `b` have in common.
fn shared(a: Rect, b: Rect) -> Rect {
    let (left, top) = (a.x.max(b.x), a.y.max(b.y));
    let (right, bottom) = (a.right().min(b.right()), a.bottom().min(b.bottom()));
    Rect::new(left, top, (right - left).max(1.0), (bottom - top).max(1.0))
}

/// The ground beside a page that is smaller than the area it is in.
fn around(c: &mut Canvas<'_>, area: Rect, page: Rect) {
    let beside = [
        Rect::new(area.x, area.y, page.x - area.x, area.h),
        Rect::new(page.right(), area.y, area.right() - page.right(), area.h),
        Rect::new(area.x, area.y, area.w, page.y - area.y),
        Rect::new(area.x, page.bottom(), area.w, area.bottom() - page.bottom()),
    ];
    for strip in beside.iter().filter(|strip| strip.w.min(strip.h) > 0.0) {
        c.fill(*strip, Theme::BLACK);
    }
}

/// The aircraft where the chart is to scale. Returns whether it is on the chart.
fn aircraft(c: &mut Canvas<'_>, view: &View<'_>, chart: &TerminalChart, sheet: Rect) -> bool {
    let (Some(scale), Some(fix)) = (&chart.scale, view.suite.sensed.gps) else {
        return false;
    };
    if scale.place(fix.at).is_none() {
        return false;
    }
    let on_screen = |at: LatLon| {
        let [x, y] = scale.project(at);
        pt(sheet.x + x as f32 * sheet.w, sheet.y + y as f32 * sheet.h)
    };
    let heading = view.suite.sensed.attitude.and_then(|a| a.heading_deg);
    let nose = heading.map_or(fix.track_deg, |deg| deg + view.suite.flight.variation_deg);
    let at = on_screen(fix.at);
    // North is not quite straight up on every part of a chart.
    let ahead = on_screen(fix.at.moved(nose, AHEAD_NM));
    let turned = (ahead.x - at.x).atan2(at.y - ahead.y);
    symbols::aircraft(c, (at, 19.0), turned, Theme::MAGENTA);
    true
}

/// The icon that says the aircraft is not on the chart, in the corner opposite the button
/// that expands it.
fn not_shown(c: &mut Canvas<'_>, area: Rect) {
    const GREY: Rgba8 = Rgba8::rgb(176, 180, 184);
    const RED: Rgba8 = Rgba8::rgb(232, 32, 32);
    let place = Rect::new(area.right() - 46.0, area.bottom() - 46.0, 40.0, 40.0);
    c.rounded(place, 5.0, Some(Theme::BLACK), Some((1.5, Theme::EDGE)));
    symbols::aircraft(c, (place.centre(), 15.0), 0.0, GREY);
    let inside = place.inset(7.0);
    for [from, to] in [
        [pt(inside.x, inside.y), pt(inside.right(), inside.bottom())],
        [pt(inside.right(), inside.y), pt(inside.x, inside.bottom())],
    ] {
        c.line(from, to, 3.0, RED);
    }
}

/// The button that gives the chart the whole page, with four arrows away from one another,
/// or takes it back, with the arrows toward one another.
fn expand_button(ui: &mut Ui<'_, '_, Act>, area: Rect, expanded: bool) {
    const ARROW: Rgba8 = Rgba8::rgb(120, 214, 232);
    let place = Rect::new(area.x + 6.0, area.bottom() - 52.0, 46.0, 46.0);
    ui.button_body(place, ButtonLook::default());
    let at = place.centre();
    for (x, y) in [(-1.0_f32, -1.0_f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        // Of an arrow turned about, the point is where the tail else is.
        let along = |far: f32| if expanded { 20.0 - far } else { far };
        let from = |a: f32, b: f32| pt(at.x + x * along(a), at.y + y * along(b));
        ui.canvas
            .path(&[from(4.0, 4.0), from(12.0, 12.0)], 3.0, ARROW);
        let head = [from(16.0, 16.0), from(6.5, 16.0), from(16.0, 6.5)];
        ui.canvas.polygon(&head, ARROW);
    }
    ui.hit(place.inset(-4.0), Act::Chart(ChartAct::Expand));
}
