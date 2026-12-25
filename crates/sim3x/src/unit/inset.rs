//! The two windows beside the compass when the flight instruments fill the screen.

mod lists;

use sim_glass::{GlassError, LayerId, PageCaps, Rect, Theme, Ui};

use sim3x_avionics::command::{Command, Select};
use sim3x_avionics::suite::settings::Inset;

use super::View;
use super::act::{Act, ListId, Page};
use super::detail::Shows;
use super::page::{self, Framing};
use super::painter::Painter;
use super::pfd;
use super::state::{INSET_BARS, RANGES_NM, nearest_range};
use super::style::bold;

/// Height of a window's title.
const TITLE_H: f32 = 22.0;
/// Names of the maps the host draws in the windows.
const MAPS: [&str; 2] = ["inset-0", "inset-1"];

/// Draws both windows, but not one that is `covered`.
pub(crate) fn draw(
    p: &mut Painter<'_>,
    view: &View<'_>,
    at: &pfd::Layout,
    covered: Option<Rect>,
) -> Result<(), GlassError> {
    let kinds = view.suite.settings.pfd.insets;
    for (index, (kind, rect)) in kinds.into_iter().zip(at.insets()).enumerate() {
        if covered.is_some_and(|over| over.contains(rect.centre())) {
            continue;
        }
        p.pane(rect);
        match kind {
            Inset::Off => {}
            Inset::Map => map(p, view, index, rect)?,
            Inset::Traffic => traffic(p, view, index, rect)?,
            _ => p.scene(|ui| plain(ui, view, (index, kind), rect))?,
        }
    }
    Ok(())
}

/// The window's frame and title. Pressing it opens the page it is a small copy of.
fn frame(ui: &mut Ui<'_, '_, Act>, rect: Rect, title: &str, opens: Act) -> Rect {
    let (head, inside) = rect.split_top(TITLE_H);
    ui.canvas.layer(LayerId::Guidance);
    ui.canvas.fill(head, Theme::WINDOW);
    ui.canvas
        .text(head.centre(), bold(PageCaps::LABEL, Theme::WHITE), title);
    ui.canvas.frame(rect, 1.5, Theme::EDGE);
    ui.hit(rect, opens);
    inside.inset(1.5)
}

fn range(view: &View<'_>, index: usize) -> f64 {
    let at = view.state.inset_range.get(index).copied().unwrap_or(11);
    RANGES_NM.get(at).copied().unwrap_or(8.0)
}

/// The name of the map in the window at `index`.
fn name_of(index: usize) -> &'static str {
    MAPS.get(index).copied().unwrap_or("inset-0")
}

fn zoom(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, index: usize, inside: Rect) {
    if !view.suite.settings.display.zoom_buttons {
        return;
    }
    let acts = [Act::ZoomInset(index, 1), Act::ZoomInset(index, -1)];
    page::zoom_buttons(ui, inside, acts);
}

fn map(p: &mut Painter<'_>, view: &View<'_>, index: usize, rect: Rect) -> Result<(), GlassError> {
    let (_, inside) = rect.split_top(TITLE_H);
    let inside = inside.inset(1.5);
    let scale_nm = nearest_range(range(view, index) / INSET_BARS);
    let framing = Framing {
        ahead: true,
        ..Framing::of_scale(inside, scale_nm)
    };
    let look = super::state::MapLook::default();
    let projection = page::frame(view.suite, &look, framing);
    // The instruments beneath are not to show through where the host has no map.
    p.scene(|ui| ui.canvas.fill(inside, Theme::BLACK))?;
    if let Some(projection) = &projection {
        p.map(page::ground(view, name_of(index), *projection));
    }
    p.scene(|ui| {
        let inside = frame(ui, rect, "Map", Act::Show(Page::Map));
        if projection.is_none() {
            ui.lines(inside, "No Position", bold(PageCaps::LABEL, Theme::YELLOW));
        }
    })?;
    let Some(projection) = &projection else {
        return Ok(());
    };
    page::small_map(p, view, projection)?;
    p.scene(|ui| {
        page::scale(ui, projection, Shows::on(view, projection).ground(), 0.0);
        if view.state.host.lacks(name_of(index)) {
            page::crossed_map(ui.canvas, inside);
        }
        zoom(ui, view, index, inside);
    })
}

fn traffic(
    p: &mut Painter<'_>,
    view: &View<'_>,
    index: usize,
    rect: Rect,
) -> Result<(), GlassError> {
    let mut inside = rect;
    p.scene(|ui| {
        inside = frame(ui, rect, "Traffic", Act::Show(Page::Traffic));
        ui.canvas.fill(inside, Theme::BLACK);
    })?;
    let range_nm = range(view, index).clamp(2.0, 40.0);
    let scope = page::Scope {
        centre: inside.centre(),
        radius: radius(inside),
        rings_nm: &[range_nm / 2.0, range_nm],
        idents: false,
        relative: view.suite.settings.hazards.traffic.relative_vectors,
        chosen: None,
    };
    scope.draw(p, view.suite, inside)?;
    p.scene(|ui| zoom(ui, view, index, inside))
}

/// Of what is round in a window.
fn radius(inside: Rect) -> f32 {
    inside.h.min(inside.w) / 2.0 - 10.0
}

fn plain(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, (index, kind): (usize, Inset), rect: Rect) {
    let suite = view.suite;
    let (title, opens) = match kind {
        Inset::FlightPlan => ("Flight Plan", Act::Show(Page::Plan)),
        Inset::GMeter => ("G Meter", Act::Send(Command::Select(Select::ResetG))),
        _ => (
            "Nearest Airports",
            Act::Show(Page::Nearest(super::act::Nearest::Airport)),
        ),
    };
    let inside = frame(ui, rect, title, opens);
    ui.canvas.fill(inside, Theme::BLACK);
    match kind {
        Inset::FlightPlan => lists::plan(ui, view, ListId::Inset(index), inside),
        Inset::GMeter => pfd::draw_g(ui, suite, inside.centre(), radius(inside)),
        _ => lists::airports(ui, view, ListId::Inset(index), inside),
    }
}
