//! The window: a strip of the map as it is set up, three of the tabs, and the settings of the
//! one in front.

use sim_glass::{GlassError, PageCaps, Rect, Rgba8, Theme, Ui, pt};

use super::super::super::View;
use super::super::super::act::{Act, ListId, MapAct, Tabs};
use super::super::super::forms;
use super::super::super::painter::Painter;
use super::super::super::state::State;
use super::super::super::style::bold;
use super::super::super::symbols;
use super::super::chart_frame::{self, Framing};
use super::super::{layers, map, weather};
use super::{TABS, field};

/// Height of the strip of the map, pixels.
const STRIP: f32 = 170.0;
/// Height of the tabs, pixels.
const BAR: f32 = 38.0;
/// Width of a tab, pixels.
const TAB: f32 = 171.0;
/// Tabs in sight at a time.
const IN_SIGHT: usize = 3;
/// The tabs behind the one in front.
const BEHIND: Rgba8 = Rgba8::rgb(20, 22, 24);

/// The first of the tabs in sight.
fn first(state: &State) -> usize {
    let first = (state.scroll(ListId::MapTabs) / TAB).round();
    (first.max(0.0) as usize).min(TABS.len() - IN_SIGHT)
}

/// Brings the tab `index`, which is now in front, in sight and shows its settings from the
/// first on.
pub(crate) fn turned_to(state: &mut State, index: usize) {
    let first = first(state).clamp((index + 1).saturating_sub(IN_SIGHT), index);
    state.scrolls.insert(ListId::MapTabs, first as f32 * TAB);
    state.scrolls.remove(&ListId::MapSettings);
}

/// Draws the window over the whole of `area`.
pub(crate) fn draw(p: &mut Painter<'_>, view: &View<'_>, area: Rect) -> Result<(), GlassError> {
    const TITLE: &str = "Map Setup";
    let mut opening = area;
    p.scene(|ui| {
        let ground = |inside: Rect| inside.split_top(STRIP).0;
        let [inside, map] = ui.window_round(area, TITLE, Some(Act::Nothing), ground);
        opening = map;
        let bar = Rect::new(area.x, area.y, area.w, 34.0).centre();
        let wide = ui.canvas.width(bold(PageCaps::TITLE, Theme::WHITE), TITLE);
        symbols::map_setup(ui.canvas, pt(bar.x - wide / 2.0 - 22.0, bar.y), 10.0);
        let (_, rest) = inside.split_top(STRIP + 6.0);
        let (bar, body) = rest.split_top(BAR);
        tabs(ui, view.state, bar);
        settings(ui, view, body);
    })?;
    strip(p, view, opening)
}

/// The map as it is set up, at the range the pilot has it at.
fn strip(p: &mut Painter<'_>, view: &View<'_>, rect: Rect) -> Result<(), GlassError> {
    let framing = Framing {
        ahead: true,
        ..Framing::of_scale(rect, view.state.map.scale_nm())
    };
    let map = chart_frame::frame(view.suite, &view.state.map, framing);
    if let Some(map) = map {
        p.map(chart_frame::ground(view, "page", map));
        map::ground_and_symbols(p, view, &map)?;
        p.scene(|ui| {
            // It shows what is chosen beneath it; the page is where it is moved.
            ui.hit(rect, Act::Nothing);
            ui.clip(rect, |ui| {
                let setup = &view.suite.settings.map;
                if setup.compass_arc && view.state.map.centre.is_none() {
                    chart_frame::compass_arc(ui, view, &map);
                }
                let zooms = [1, -1].map(|steps| Act::Map(MapAct::Zoom(steps)));
                chart_frame::chrome_of(ui, view, &map, zooms);
                weather::ages(ui, view, &map, &weather::shown(view, &map), 0.0);
            });
        })?;
    } else {
        p.scene(|ui| layers::no_position(ui.canvas, rect))?;
    }
    p.scene(|ui| ui.canvas.frame(rect, 1.5, Theme::EDGE))
}

/// Three of the tabs. A finger draws the others in sight; so do the arrows, which are lit
/// where there are more.
fn tabs(ui: &mut Ui<'_, '_, Act>, state: &State, bar: Rect) {
    let hidden = TABS.len() - IN_SIGHT;
    ui.hit(
        bar,
        Act::Scroll(ListId::MapTabs, (hidden as f32 * TAB) as u32),
    );
    let (chosen, first) = (state.tab(Tabs::MapSetup), first(state));
    let row = Rect::centred(bar.centre(), TAB * IN_SIGHT as f32, bar.h);
    let foot = bar.bottom();
    ui.canvas
        .path(&[pt(bar.x, foot), pt(bar.right(), foot)], 1.5, Theme::EDGE);
    for (place, (index, (name, ..))) in TABS
        .iter()
        .enumerate()
        .skip(first)
        .take(IN_SIGHT)
        .enumerate()
    {
        let cell = row.cell([IN_SIGHT, 1], [place, 0], 6.0);
        let lit = index == chosen;
        let top = cell.y + if lit { 0.0 } else { 3.0 };
        let shape = [
            pt(cell.x, foot),
            pt(cell.x, top + 5.0),
            pt(cell.x + 5.0, top),
            pt(cell.right() - 5.0, top),
            pt(cell.right(), top + 5.0),
            pt(cell.right(), foot),
        ];
        // The one in front has no line between it and what is on it.
        let ground = if lit { Theme::WINDOW } else { BEHIND };
        ui.canvas.polygon(&shape, ground);
        ui.canvas.path(&shape, 1.5, Theme::EDGE);
        if lit {
            let edge = [
                pt(cell.x + 5.0, top + 1.5),
                pt(cell.right() - 5.0, top + 1.5),
            ];
            ui.canvas.path(&edge, 3.0, Theme::CYAN);
        }
        let style = bold(PageCaps::ROW, Theme::WHITE);
        ui.canvas
            .text_fitted(cell.centre(), style, cell.w - 12.0, name);
        ui.hit(cell, Act::Tab(Tabs::MapSetup, index));
    }
    let before = first.checked_sub(1);
    let after = Some(first + IN_SIGHT).filter(|next| *next < TABS.len());
    for (side, tab) in [(-1.0, before), (1.0, after)] {
        let at = pt(
            bar.centre().x + side * (bar.w + TAB * IN_SIGHT as f32) / 4.0,
            bar.centre().y,
        );
        let half = side * 5.0;
        let arrow = [
            pt(at.x - half, at.y - 8.0),
            pt(at.x + half, at.y),
            pt(at.x - half, at.y + 8.0),
        ];
        let colour = if tab.is_some() {
            Theme::GREEN
        } else {
            Theme::RULE
        };
        ui.canvas.polygon(&arrow, colour);
        if let Some(tab) = tab {
            let place = Rect::centred(at, 16.0, bar.h);
            ui.hit(place, Act::Tab(Tabs::MapSetup, tab));
        }
    }
}

/// The settings of the tab in front.
fn settings(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, body: Rect) {
    let fields = TABS.get(view.state.tab(Tabs::MapSetup));
    let fields = fields.map_or_else(Vec::new, |(_, fields, _)| fields(view));
    let list = (ListId::MapSettings, body.inset(4.0), field::TALL);
    let mut fields: Vec<_> = fields.into_iter().map(Some).collect();
    forms::list(ui, view.state, list, fields.len(), |ui, index, cell| {
        if let Some(field) = fields.get_mut(index).and_then(Option::take) {
            field.draw(ui, cell.inset(2.0));
        }
    });
}
