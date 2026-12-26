//! Where the aircraft is, how it is known, and fields of the pilot's choosing.

mod satellites;

use sim_glass::{ButtonLook, PageCaps, Rect, Theme, Ui, pt};

use sim3x_avionics::Suite;
use sim3x_avionics::command::Command;
use sim3x_avionics::earth::wrap_360;
use sim3x_avionics::navdata::{NavPoint, PointKind};
use sim3x_avionics::sensed::GpsFix;
use sim3x_avionics::suite::receiver::GpsCommand;
use sim3x_avionics::suite::timers::TimerCommand;

use super::super::View;
use super::super::act::{Act, Choices, Entry, FieldPlace, PointFor, Popup, Tabs};
use super::super::fields;
use super::super::forms::{self, Row};
use super::super::popup::mark_here;
use super::super::position::{letter, written};
use super::super::style::{bold, compass, distance};
use super::super::symbols::{self, Ground};

/// The eight points of the compass, from north.
const POINTS: [&str; 8] = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"];

/// The kinds of landmark the present position can be given from, and their names.
const LANDMARKS: [(&str, Option<PointKind>); 7] = [
    ("Automatic", None),
    ("Airport", Some(PointKind::Airport)),
    ("VOR", Some(PointKind::Vor)),
    ("NDB", Some(PointKind::Ndb)),
    ("Intersection", Some(PointKind::Fix)),
    ("City", Some(PointKind::City)),
    ("Waypoint", Some(PointKind::User)),
];

/// The panel with the position: where it begins from the corner of the page and how high it
/// is, pixels.
const HEAD: [f32; 2] = [2.0, 135.0];
/// The tabs: how far their top and the panel beneath are from the top of the page, and the
/// width of one.
const TABS: [f32; 2] = [145.0, 180.5];
const TAB_W: f32 = 188.0;

/// The page.
pub(super) fn draw(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, area: Rect) {
    ui.canvas.fill(area, Theme::BENEATH);
    let [aside, tall] = HEAD;
    let page = Rect::new(area.x + aside, area.y, area.w - 2.0 * aside, area.h - aside);
    let head = Rect::new(page.x, page.y + aside, page.w, tall);
    ui.panel(head, Some(Theme::WINDOW));
    let shine = Rect::new(head.x + 2.5, head.y + 2.0, head.w - 5.0, 26.0);
    ui.canvas.gloss(shine, Theme::BUTTON_TOP, Theme::WINDOW);
    position(ui, view, area);
    let [top, panel] = TABS;
    let rest = Rect::new(page.x, page.y + top, page.w, page.h - top);
    let names = ["Satellite Status", "Data Fields"];
    let size = [TAB_W, panel - top];
    let body = forms::tabs_apart(ui, view.state, rest, (Tabs::Info, &names), size);
    if view.state.tab(Tabs::Info) == 0 {
        satellites::draw(ui, view.suite, body);
    } else {
        data_fields(ui, view.suite, body.inset(4.0));
    }
}

/// Asks whether to store the present position, then offers to name it.
fn mark(view: &View<'_>, fix: GpsFix) -> Popup {
    let question = "Store a waypoint at the present position?";
    Popup::asking(question, mark_here(view, fix.at))
}

/// Letters the position and how well it is known, and where that is from a landmark.
fn position(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, page: Rect) {
    let suite = view.suite;
    let at = |x: f32, y: f32| pt(page.x + x, page.y + y);
    let title = bold(PageCaps::ROW, Theme::WHITE);
    ui.canvas
        .text(at(page.w / 2.0, 14.8), title, "Current Position");
    let style = bold(PageCaps::LABEL, Theme::WHITE);
    let fix = suite.sensed.gps;
    let nowhere = || ["N  __°__.___'", "W ___°__.___'"].map(str::to_owned);
    let lines = fix.map_or_else(nowhere, |fix| written(fix.at, suite.settings.position));
    // The lines of a grid are longer than those in degrees.
    let widths = lines.iter().map(|line| ui.canvas.width(style, line));
    let wide = widths.fold(125.0, f32::max) + 16.0;
    let button = Rect::new(page.x + 9.0, page.y + 30.0, wide, 43.0);
    ui.button_body(button, ButtonLook::default());
    letter(ui.canvas, button.centre(), style, 15.3, &lines);
    if let Some(fix) = fix {
        ui.hit(button, Act::Open(mark(view, fix)));
    }
    let accuracy = fix.map_or_else(
        || "____".to_owned(),
        |fix| format!("{:.0}", fix.accuracy_ft),
    );
    forms::measured(ui, at(page.w - 15.0, 40.9), style, (&accuracy, "FT"));
    let taken = ui.canvas.width(style, &accuracy) + 24.0;
    let name = at(page.w - 15.0 - taken.max(50.0), 40.9);
    ui.canvas.text(name, style.right(), "Accuracy");
    let rule = [at(9.0, 80.0), at(page.w - 8.0, 80.0)];
    ui.canvas.path(&rule, 1.0, Theme::EDGE);
    if let Some((fix, landmark)) = fix.zip(view.cache.landmark.as_ref()) {
        from_landmark(ui, view, fix, landmark, page);
    }
}

/// The present position as it lies from a landmark.
fn from_landmark(
    ui: &mut Ui<'_, '_, Act>,
    view: &View<'_>,
    fix: GpsFix,
    landmark: &NavPoint,
    page: Rect,
) {
    let at = |x: f32, y: f32| pt(page.x + x, page.y + y);
    let named = if landmark.name.is_empty() || *landmark.name == *landmark.ident {
        landmark.ident.to_string()
    } else if landmark.kind == PointKind::City {
        landmark.name.to_string()
    } else {
        format!("{} ({})", landmark.name, landmark.ident)
    };
    let title = format!("From {named}:");
    let style = bold(PageCaps::LABEL, Theme::WHITE);
    ui.canvas
        .text_fitted(at(9.7, 92.2), style.left(), page.w - 20.0, &title);
    const Y: f32 = 118.4;
    let place = (at(20.8, Y), 10.0);
    symbols::known(ui.canvas, view.db, place, landmark, Ground::Coloured);
    let course = landmark.at.course_deg(fix.at);
    let toward = (wrap_360(course + 22.5) / 45.0) as usize;
    let far = distance(landmark.at.distance_nm(fix.at));
    let bearing = compass(course - view.suite.flight.variation_deg);
    let toward = POINTS.get(toward).copied().unwrap_or("N");
    forms::measured(ui, at(94.5, Y), style, (&far, "NM"));
    ui.canvas.text(at(129.0, Y), style, toward);
    forms::measured(ui, at(207.7, Y), style, (&bearing, "°M"));
}

fn data_fields(ui: &mut Ui<'_, '_, Act>, suite: &Suite, area: Rect) {
    let chosen = &suite.settings.info_fields.0;
    let rows = chosen.len().div_ceil(2).max(1);
    let tall = (area.h / rows as f32).min(84.0);
    let grid = Rect::new(area.x, area.y, area.w, tall * rows as f32);
    for (index, field) in chosen.iter().enumerate() {
        let cell = grid.cell([2, rows], [index % 2, index / 2], 6.0);
        let shown = fields::value(suite, *field);
        let look = ButtonLook::default();
        let act = Act::Open(Popup::Field(FieldPlace::Page(index)));
        let figure = (shown.text.as_str(), shown.unit);
        let [name, _] = field.on_the_page();
        forms::measured_setting(ui, cell, (name, figure), look, act);
    }
}

/// Where the receiver is to look for the satellites that should be over the aircraft.
fn new_location() -> Popup {
    let automatic = Act::SendClose(Command::Gps(GpsCommand::Automatic));
    let options = vec![
        ("Automatic".to_owned(), automatic),
        ("Use Map".to_owned(), Act::Pick(PointFor::Location)),
        (
            "Use Identifier".to_owned(),
            Act::All(vec![
                Act::Close,
                Act::Enter(Entry::Point(PointFor::Location)),
            ]),
        ),
    ];
    Popup::Choices(Box::new(Choices {
        title: "New Location".to_owned(),
        options,
        chosen: None,
    }))
}

/// The page's menu.
pub(super) fn menu(view: &View<'_>) -> Vec<Row> {
    let mut rows = Vec::new();
    if let Some(fix) = view.suite.sensed.gps {
        rows.push(Row::Button(
            "Mark Waypoint".to_owned(),
            Act::Instead(mark(view, fix)),
        ));
    }
    if view.suite.receiver.searches() {
        rows.push(Row::Button(
            "New Location".to_owned(),
            Act::Instead(new_location()),
        ));
    }
    let chosen = LANDMARKS
        .iter()
        .position(|(_, kind)| *kind == view.state.landmark);
    let options = LANDMARKS.map(|(name, kind)| {
        let act = Act::All(vec![Act::Landmark(kind), Act::Close]);
        (name.to_owned(), act)
    });
    let types = Popup::Choices(Box::new(Choices {
        title: "Nearest Type".to_owned(),
        options: options.to_vec(),
        chosen,
    }));
    rows.push(Row::Button(
        "Change Nearest Type".to_owned(),
        Act::Instead(types),
    ));
    let reset = Command::Timer(TimerCommand::ResetFlight);
    rows.push(Row::Button(
        "Reset Flight Timer".to_owned(),
        Act::SendClose(reset),
    ));
    rows
}
