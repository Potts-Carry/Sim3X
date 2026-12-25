//! What stands round the tabs of the page: the box with the name, and the panel.

use sim_glass::{ButtonLook, PageCaps, Rect, Theme, Ui, pt};

use sim3x_avionics::navdata::{Airport, NavPoint, PointKind};

use super::super::super::View;
use super::super::super::act::waypoint_tab::{
    CHARTS, DIRECTORY, FREQUENCIES, INFO, NOTICES, RUNWAYS, WEATHER,
};
use super::super::super::act::{Act, Entry, PointFor, Tabs};
use super::super::super::forms;
use super::super::super::style::bold;
use super::super::super::symbols::{self, Ground};
use super::facts;

/// Room round the parts of the page at the left, above and beneath, pixels.
const ROUND: f32 = 11.0;
/// Between them and the right side of the page.
const RIGHT: f32 = 3.0;
/// Height of the box with the name.
const HEAD: f32 = 66.0;
/// Where the panel begins beneath the top of the page.
const PANEL: f32 = 87.0;
/// Width of the column of tabs.
const TABS: f32 = 92.0;

/// The tabs in their order.
const NAMES: [(usize, &str); 7] = [
    (INFO, "Info"),
    (FREQUENCIES, "Freq"),
    (RUNWAYS, "Runway"),
    (WEATHER, "Weather"),
    (NOTICES, "NOTAM"),
    (DIRECTORY, "Directory"),
    (CHARTS, "Charts"),
];

/// Where the parts of the page of `point` are.
pub(crate) struct Frame<'a> {
    area: Rect,
    /// What the tab in front has to itself.
    pub(crate) panel: Rect,
    point: Option<&'a NavPoint>,
}

/// Whether `point` is an airport, which alone has tabs.
pub(super) fn is_airport(point: Option<&NavPoint>) -> bool {
    point.is_some_and(|point| point.kind == PointKind::Airport)
}

/// The tabs there are.
pub(super) fn tabs(view: &View<'_>) -> impl Iterator<Item = (usize, &'static str)> {
    let directory = view.db.has_directory();
    let tabs = NAMES.into_iter();
    tabs.filter(move |(index, _)| *index != DIRECTORY || directory)
}

/// What the database has on `point` if it is an airport.
pub(super) fn airport<'a>(view: &View<'a>, point: &NavPoint) -> Option<&'a Airport> {
    let detail = view.cache.detail(&point.ident);
    detail
        .map(|detail| &detail.airport)
        .filter(|_| point.kind == PointKind::Airport)
}

impl<'a> Frame<'a> {
    /// The parts of the page that has `area`.
    pub(super) fn of(area: Rect, point: Option<&'a NavPoint>) -> Self {
        let column = if is_airport(point) { TABS } else { 0.0 };
        let wide = area.w - ROUND - RIGHT + 1.0 - column;
        let tall = area.h - PANEL - ROUND;
        Self {
            area,
            panel: area.part([ROUND - 1.0, PANEL], [wide, tall]),
            point,
        }
    }

    /// Draws all but what is in the panel. What lies beneath the scene shows through
    /// `opening`.
    pub(crate) fn draw(&self, ui: &mut Ui<'_, '_, Act>, view: &View<'_>, opening: Option<Rect>) {
        let (area, panel) = (self.area, self.panel);
        // Nothing is left open where a picture is not there.
        let opening = opening.unwrap_or_else(|| Rect::centred(panel.centre(), 0.0, 0.0));
        for (whole, ground) in [(area, Theme::BENEATH), (panel.inset(1.0), Theme::WINDOW)] {
            for part in whole.around(opening) {
                ui.canvas.fill(part, ground);
            }
        }
        let head = area.part([ROUND, ROUND], [area.w - ROUND - RIGHT, HEAD]);
        header(ui, view, head, self.point);
        if !is_airport(self.point) {
            ui.panel(panel, None);
            return;
        }
        let chosen = view.state.tab(Tabs::Waypoint);
        let there: Vec<usize> = tabs(view).map(|(index, _)| index).collect();
        let named = tabs(view).map(|(index, name)| {
            let act = Act::Tab(Tabs::Waypoint, index);
            (name, index == chosen, act)
        });
        forms::side_tabs(
            ui,
            panel,
            TABS,
            named.collect(),
            |canvas, place, at, half| {
                if let Some(index) = there.get(place) {
                    symbols::tab(canvas, at, half, *index);
                }
            },
        );
    }
}

/// The identifier and the names, which are pressed to look at another waypoint.
fn header(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, head: Rect, point: Option<&NavPoint>) {
    ui.button_body(head, ButtonLook::default());
    ui.hit(head, Act::Enter(Entry::Point(PointFor::Look)));
    let Some(point) = point else {
        ui.lines(head, "Enter Waypoint", bold(PageCaps::TITLE, Theme::CYAN));
        return;
    };
    let airport = airport(view, point);
    let place = (pt(head.x + 21.5, head.y + 33.5), 11.5);
    symbols::known(ui.canvas, view.db, place, point, Ground::Coloured);
    let [upper, lower] = [head.y + 21.0, head.y + 48.0];
    let (left, right) = (head.x + 45.0, head.right() - 19.0);
    let ident = bold(PageCaps::TITLE, Theme::CYAN).left();
    ui.canvas.text(pt(left, upper), ident, &point.ident);
    let white = bold(PageCaps::LABEL, Theme::WHITE);
    let kind = facts::kind(point, airport);
    ui.canvas.text(pt(right, upper), white.right(), &kind);
    let place = facts::whereabouts(view, point, airport);
    ui.canvas
        .text_fitted(pt(right, lower), white.right(), head.w * 0.34, &place);
    let taken = ui.canvas.width(white, &place).min(head.w * 0.34);
    let room = right - left - taken - 12.0;
    ui.canvas
        .text_fitted(pt(left, lower), white.left(), room, &point.name);
}
