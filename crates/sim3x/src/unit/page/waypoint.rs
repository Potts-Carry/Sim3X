//! What is known of a waypoint.

mod directory;
mod facts;
mod frequencies;
mod morse;
mod terminal;

use sim_glass::{ButtonLook, GlassError, MapProjection, Rect, Rgba8, Theme, Ui, pt};

use sim3x_avionics::navdata::{NavPoint, PointKind, ProcedureKind};

use super::super::View;
use super::super::act::waypoint_tab::{
    CHARTS, DIRECTORY, FREQUENCIES, INFO, NOTICES, RUNWAYS, WEATHER,
};
use super::super::act::{Act, Entry, MapAct, PointFor, Popup, Tabs};
use super::super::detail::Shows;
use super::super::fields::magnetic;
use super::super::forms::Row;
use super::super::painter::Painter;
use super::super::planning::Worked;
use super::super::popup::{choose_radio, deleting, editing, is_stored};
use super::super::position::written;
use super::super::style::{bold, distance, plain};
use super::super::symbols::{self, Ground};
use super::chart_frame::{self, Framing};
use super::{features, map, runways, weather};

pub(crate) use frequencies::list as frequency_list;

/// Height of the box with the name.
const HEAD_H: f32 = 58.0;
/// Width of the column of tabs.
const TABS_W: f32 = 74.0;

/// The tabs in their order.
const TABS: [(usize, &str); 7] = [
    (INFO, "Info"),
    (FREQUENCIES, "Freq"),
    (RUNWAYS, "Runway"),
    (WEATHER, "Weather"),
    (NOTICES, "NOTAM"),
    (DIRECTORY, "Directory"),
    (CHARTS, "Charts"),
];

/// The tabs there are.
fn tabs(view: &View<'_>) -> impl Iterator<Item = (usize, &'static str)> {
    let directory = view.db.has_directory();
    let tabs = TABS.into_iter();
    tabs.filter(move |(index, _)| *index != DIRECTORY || directory)
}

/// The page.
pub(super) fn draw(
    p: &mut Painter<'_>,
    view: &View<'_>,
    area: Rect,
) -> Result<Option<MapProjection>, GlassError> {
    let (head, rest) = area.split_top(HEAD_H);
    let point = view.state.subject(view.suite);
    if let Some(chart) = terminal::expanded(view, point) {
        return terminal::page(p, view, area, chart).map(|()| None);
    }
    let airport = point.is_some_and(|point| point.kind == PointKind::Airport);
    let body = if airport {
        rest.split_left(rest.w - TABS_W).0
    } else {
        rest
    };
    p.scene(|ui| {
        ui.canvas.fill(head, Theme::PANEL);
        header(ui, view, head.inset(3.0), point);
        if airport {
            side_tabs(ui, view, Rect::new(body.right(), rest.y, TABS_W, rest.h));
        }
    })?;
    let Some(point) = point else {
        p.scene(|ui| map::words(ui, rest, "Touch above to enter a waypoint"))?;
        return Ok(None);
    };
    let chosen = view.state.tab(Tabs::Waypoint);
    let mut there = tabs(view).filter(|(index, _)| airport && *index == chosen);
    let tab = there.next().map_or(INFO, |(index, _)| index);
    match tab {
        INFO => return about(p, view, body, point).map(Some),
        RUNWAYS => runways::draw(p, view, body, point)?,
        CHARTS => terminal::draw(p, view, body, point)?,
        _ => p.scene(|ui| {
            ui.canvas.fill(body, Theme::PANEL);
            match tab {
                FREQUENCIES => frequencies::draw(ui, view, body, point),
                WEATHER => weather::report(ui, view, body, &point.ident),
                NOTICES => weather::notices(ui, view, body, &point.ident),
                _ => directory::draw(ui, view, body, point),
            }
        })?,
    }
    Ok(None)
}

/// The identifier and the names, which are pressed to look at another waypoint.
fn header(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, head: Rect, point: Option<&NavPoint>) {
    ui.button_body(head, ButtonLook::default());
    ui.hit(head, Act::Enter(Entry::Point(PointFor::Look)));
    let Some(point) = point else {
        ui.lines(head, "Enter Waypoint", bold(14.0, Theme::CYAN));
        return;
    };
    let detail = view.cache.detail(&point.ident);
    let airport = detail
        .map(|detail| &detail.airport)
        .filter(|_| point.kind == PointKind::Airport);
    let place = (pt(head.x + 24.0, head.centre().y), 11.0);
    symbols::known(ui.canvas, view.db, place, point, Ground::Coloured);
    let left = head.x + 48.0;
    ui.canvas.text(
        pt(left, head.y + 17.0),
        bold(16.0, Theme::CYAN).left(),
        &point.ident,
    );
    let white = plain(11.5, Theme::WHITE);
    ui.canvas.text_within(
        pt(left, head.y + 38.0),
        white.left(),
        head.w * 0.56,
        &point.name,
    );
    let right = head.right() - 10.0;
    ui.canvas.text(
        pt(right, head.y + 17.0),
        white.right(),
        &facts::kind(point, airport),
    );
    ui.canvas.text_within(
        pt(right, head.y + 38.0),
        white.right(),
        head.w * 0.34,
        &facts::whereabouts(view, point, airport),
    );
}

/// The tabs down the right side.
fn side_tabs(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, area: Rect) {
    ui.canvas.fill(area, Theme::PANEL);
    let chosen = view.state.tab(Tabs::Waypoint);
    for (place, (index, name)) in tabs(view).enumerate() {
        let cell = Rect::new(
            area.x + 2.0,
            area.y + place as f32 * 70.0,
            area.w - 4.0,
            66.0,
        );
        // The tab that is open is of a piece with what lies beside it.
        let ground = if index == chosen {
            Theme::BLACK
        } else {
            Rgba8::rgb(44, 48, 52)
        };
        ui.canvas
            .rounded(cell, 6.0, Some(ground), Some((1.5, Theme::EDGE)));
        if index == chosen {
            let light = Rect::new(cell.right() - 6.0, cell.y + 4.0, 4.0, cell.h - 8.0);
            ui.canvas.fill(light, Rgba8::rgb(20, 150, 232));
        }
        symbols::tab(ui.canvas, pt(cell.centre().x, cell.y + 26.0), 12.0, index);
        let at = pt(cell.centre().x, cell.bottom() - 12.0);
        ui.canvas.text(at, bold(10.5, Theme::WHITE), name);
        ui.hit(cell, Act::Tab(Tabs::Waypoint, index));
    }
}

/// The map round the waypoint and where it is.
fn about(
    p: &mut Painter<'_>,
    view: &View<'_>,
    area: Rect,
    point: &NavPoint,
) -> Result<MapProjection, GlassError> {
    let airport = view
        .cache
        .detail(&point.ident)
        .map(|detail| &detail.airport)
        .filter(|_| point.kind == PointKind::Airport);
    let (facts_at, rest) = area.split_top(46.0);
    let (rect, foot) = rest.split_bottom(40.0);
    let range_nm = view.state.map.range_nm();
    let framing = Framing {
        rect,
        range_nm,
        ahead: false,
    };
    let centre = view.state.map.centre.unwrap_or(point.at);
    let up = chart_frame::up(view.suite, &view.state.map, framing);
    let map = chart_frame::looking_at(centre, up, framing);
    p.map(chart_frame::ground(view, "page", map));
    map::ground_and_symbols(p, view, &map)?;
    p.scene(|ui| {
        ui.clip(rect, |ui| {
            let at = map.project(point.at.lat_deg, point.at.lon_deg);
            // The map may leave it out, or draw an airport over a station that stands there.
            let ground = Shows::on(view, &map).ground();
            symbols::known(ui.canvas, view.db, (at, 11.0), point, ground);
            ui.canvas.ring(at, 15.0, 2.0, Theme::WHITE);
            chart_frame::chrome(ui, view, &map);
            features::draw(ui, view, &map);
        });
        facts::draw(ui, view, facts_at, (point, airport));
        ui.canvas.fill(foot, Theme::PANEL);
        position(ui, view, foot.inset(4.0), point);
    })?;
    Ok(map)
}

fn position(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, foot: Rect, point: &NavPoint) {
    if let Some(fix) = view.suite.sensed.gps {
        let text = format!(
            "Brg {}   Dist {}NM",
            magnetic(view.suite, fix.at.course_deg(point.at)),
            distance(fix.at.distance_nm(point.at))
        );
        let at = pt(foot.x + 4.0, foot.centre().y);
        ui.canvas.text(at, bold(12.0, Theme::WHITE).left(), &text);
    }
    let [north, east] = written(point.at, view.suite.settings.position);
    for (index, line) in (0_u8..).zip([north, east]) {
        let at = pt(foot.right() - 4.0, foot.y + 8.0 + f32::from(index) * 16.0);
        ui.canvas.text(at, plain(11.0, Theme::WHITE).right(), &line);
    }
}

/// Which radio a frequency goes to.
pub(crate) fn radios(name: &str, khz: u32) -> Act {
    Act::Open(choose_radio(name, khz))
}

/// The page's menu.
pub(super) fn menu(view: &View<'_>) -> Vec<Row> {
    let Some(point) = view.state.subject(view.suite) else {
        return Vec::new();
    };
    let take = |what| Act::Take(what, Box::new(point.clone()));
    let end = view.suite.fms.plan.points.len();
    let mut rows = vec![Row::Button("Direct-To".to_owned(), take(PointFor::Direct))];
    if Worked::Active.is_open(view.suite) {
        let add = take(PointFor::Insert(end));
        rows.push(Row::Button("Add to Flight Plan".to_owned(), add));
    }
    if point.kind == PointKind::Airport {
        let approaches = Popup::Procedures {
            airport: point.ident.clone(),
            kind: ProcedureKind::Approach,
        };
        rows.push(Row::Button(
            "Select Approach".to_owned(),
            Act::Instead(approaches),
        ));
    }
    if is_stored(view, point) {
        rows.push(Row::Button(
            "Edit Waypoint".to_owned(),
            Act::Instead(editing(point)),
        ));
        rows.push(Row::Button(
            "Delete Waypoint".to_owned(),
            Act::Instead(deleting(point)),
        ));
    } else {
        rows.push(Row::Button(
            "Show on Map".to_owned(),
            Act::All(vec![
                Act::Show(super::super::act::Page::Map),
                Act::Map(MapAct::Go(point.at)),
            ]),
        ));
    }
    rows
}
