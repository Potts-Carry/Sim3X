//! What stands at the head of a window or a page: its title with its sign, and its tabs.

use sim_glass::{Canvas, PageCaps, Point, Rect, Rgba8, Theme, Ui, pt};

use super::super::act::{Act, Tabs};
use super::super::state::State;
use super::super::style::bold;

/// Height of the tabs whose names have one line and of those with two, pixels.
const TALL: [f32; 2] = [40.0, 61.0];
/// Room between two tabs, pixels.
const APART: f32 = 10.0;
/// How far the first tab and the last are from the sides of the panel, pixels.
const ASIDE: f32 = 11.5;
/// How far what is on a tab is from the line round it, pixels.
const WITHIN: f32 = 4.0;
/// The light under the upper edge of the tab in front, from its left to its right, and in
/// how many parts it is drawn.
const LIGHT: [Rgba8; 2] = [Rgba8::rgb(10, 185, 225), Rgba8::rgb(45, 125, 210)];
const LIGHT_PARTS: u8 = 12;
/// The line round the tabs behind the one in front.
pub(super) const BEHIND: Rgba8 = Rgba8::rgb(92, 94, 96);

/// Draws `title` in the middle of `bar` with a sign left of it, which `sign` draws round
/// the point it is given, `wide` pixels wide.
pub(crate) fn titled(
    ui: &mut Ui<'_, '_, Act>,
    bar: Rect,
    title: &str,
    wide: f32,
    sign: impl FnOnce(&mut Canvas<'_>, Point),
) {
    const GAP: f32 = 7.5;
    let style = bold(PageCaps::TITLE, Theme::WHITE).left();
    let whole = wide + GAP + ui.canvas.width(style, title);
    let at = pt(bar.centre().x - whole / 2.0, bar.centre().y);
    sign(ui.canvas, pt(at.x + wide / 2.0, at.y));
    ui.canvas.text(pt(at.x + wide + GAP, at.y), style, title);
}

/// Draws a tab over `cell`, whose foot is the head of the panel it belongs to. The one in
/// `front` has no line between it and the panel.
pub(crate) fn tab(ui: &mut Ui<'_, '_, Act>, cell: Rect, name: &str, front: bool) {
    const CORNER: f32 = 5.0;
    let foot = cell.bottom() + if front { 1.5 } else { -1.5 };
    let shape = [
        pt(cell.x, foot),
        pt(cell.x, cell.y + CORNER),
        pt(cell.x + CORNER, cell.y),
        pt(cell.right() - CORNER, cell.y),
        pt(cell.right(), cell.y + CORNER),
        pt(cell.right(), foot),
    ];
    ui.canvas.polygon(&shape, Theme::WINDOW);
    if !front {
        let upper = Rect::new(cell.x, cell.y + 2.0, cell.w, cell.h * 0.45);
        ui.canvas.gloss(upper, Theme::BUTTON_TOP, Theme::WINDOW);
    } else {
        let light = Rect::new(cell.x + 3.0, cell.y + 1.25, cell.w - 6.0, 3.5);
        let [from, to] = LIGHT;
        for part in 0..LIGHT_PARTS {
            let part = f32::from(part);
            let wide = light.w / f32::from(LIGHT_PARTS);
            let colour = Theme::mix(from, to, part / f32::from(LIGHT_PARTS - 1));
            let place = Rect::new(light.x + part * wide, light.y, wide, light.h);
            ui.canvas.fill(place, colour);
        }
    }
    let (thick, edge) = if front {
        (2.5, Theme::FRAME)
    } else {
        (2.0, BEHIND)
    };
    ui.canvas.path(&shape, thick, edge);
    let size = if name.contains('\n') {
        PageCaps::LABEL
    } else {
        PageCaps::ROW
    };
    ui.lines(cell.inset(6.0), name, bold(size, Theme::WHITE));
}

/// Draws a row of tabs with the panel they belong to, and returns what lies on it.
pub(crate) fn tabs(
    ui: &mut Ui<'_, '_, Act>,
    state: &State,
    area: Rect,
    set: Tabs,
    names: &[&str],
) -> Rect {
    let panel = tabs_round(ui, state, area, set, names).inset(-WITHIN);
    // The front tab is one with the panel: only what the tabs leave free is filled.
    ui.canvas.fill(panel.inset(1.5), Theme::WINDOW);
    panel.inset(WITHIN)
}

/// The same with a panel that lets show what lies beneath the scene.
pub(crate) fn tabs_round(
    ui: &mut Ui<'_, '_, Act>,
    state: &State,
    area: Rect,
    set: Tabs,
    names: &[&str],
) -> Rect {
    let two_lines = names.iter().any(|name| name.contains('\n'));
    let [one, two] = TALL;
    let tall = if two_lines { two } else { one };
    row(ui, state, area, (set, names), [names.len() as f32, tall])
}

/// The same for a set of `columns` tabs of which the aircraft has only the first ones: they
/// are as large as if all were there.
pub(crate) fn first_tabs(
    ui: &mut Ui<'_, '_, Act>,
    state: &State,
    area: Rect,
    (set, names): (Tabs, &[&str]),
    columns: f32,
) -> Rect {
    row(ui, state, area, (set, names), [columns, TALL[1]])
}

/// The same with tabs of a `size` of their own, each in the middle of its share of the
/// panel. Returns the panel.
pub(crate) fn tabs_apart(
    ui: &mut Ui<'_, '_, Act>,
    state: &State,
    area: Rect,
    (set, names): (Tabs, &[&str]),
    [wide, tall]: [f32; 2],
) -> Rect {
    let (bar, panel) = area.split_top(tall);
    ui.panel(panel, Some(Theme::WINDOW));
    let chosen = state.tab(set).min(names.len().saturating_sub(1));
    let inside = bar.inset(7.0);
    let share = inside.w / names.len().max(1) as f32;
    for (index, name) in names.iter().enumerate() {
        let x = inside.x + (index as f32 + 0.5) * share;
        let cell = Rect::centred(pt(x, bar.centre().y), wide, tall);
        tab(ui, cell, name, index == chosen);
        ui.hit(cell, Act::Tab(set, index));
    }
    panel
}

fn row(
    ui: &mut Ui<'_, '_, Act>,
    state: &State,
    area: Rect,
    (set, names): (Tabs, &[&str]),
    [columns, tall]: [f32; 2],
) -> Rect {
    let (bar, panel) = area.split_top(tall);
    ui.panel(panel, None);
    let chosen = state.tab(set).min(names.len().saturating_sub(1));
    let wide = (bar.w - 2.0 * ASIDE - (columns - 1.0) * APART) / columns;
    for (index, name) in names.iter().enumerate() {
        let x = ASIDE + index as f32 * (wide + APART);
        let cell = bar.part([x, 1.0], [wide, bar.h - 1.0]);
        tab(ui, cell, name, index == chosen);
        ui.hit(cell, Act::Tab(set, index));
    }
    panel.inset(WITHIN)
}
