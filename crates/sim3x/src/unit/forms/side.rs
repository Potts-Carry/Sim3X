//! The tabs down the right side of a page.

use std::f32::consts::FRAC_PI_2;

use sim_glass::{Canvas, PageCaps, Point, Rect, Rgba8, Theme, Ui, pt};

use super::super::act::Act;
use super::super::style::bold;
use super::tabs::BEHIND;

/// Radius of the corners, pixels.
const CORNER: f32 = 5.0;
/// Room between two tabs, pixels.
const APART: f32 = 9.5;
/// What the panel is at least longer than its tabs, pixels.
const LONGER: f32 = 13.0;
/// How far the middle of a name is from the foot of its tab, pixels.
const NAME: f32 = 14.0;
/// The right side of a tab that lies behind.
const LIT_SIDE: Rgba8 = Rgba8::rgb(74, 79, 82);
/// The light at the right of the one in front, from its top to its foot.
const LIGHT: [Rgba8; 2] = [Rgba8::rgb(8, 188, 232), Rgba8::rgb(30, 126, 206)];

/// A tab: its name, whether it is in front and what it does.
pub(crate) type SideTab = (&'static str, bool, Act);

/// Draws the frame of `panel` with `tabs` down its right side, `wide` pixels wide, as many
/// as it has room for one beneath the other. The one in front opens into the panel. `sign`
/// draws the sign of a tab round the point it is given, half its size told.
pub(crate) fn side_tabs(
    ui: &mut Ui<'_, '_, Act>,
    panel: Rect,
    wide: f32,
    tabs: Vec<SideTab>,
    sign: impl Fn(&mut Canvas<'_>, usize, Point, f32),
) {
    ui.panel(panel, None);
    let count = tabs.len().max(1) as f32;
    let pitch = ((panel.h - LONGER) / count).floor();
    let aside = (panel.h - (count * pitch - APART)) / 2.0;
    for (index, (name, front, act)) in tabs.into_iter().enumerate() {
        let y = panel.y + aside + index as f32 * pitch;
        let cell = Rect::new(panel.right(), y, wide, pitch - APART);
        side_tab(ui.canvas, cell, front);
        let at = pt(cell.centre().x, cell.bottom() - NAME);
        // The sign is in the middle of what the name leaves above it.
        let above = (at.y - cell.y - 10.0) / 2.0;
        sign(ui.canvas, index, pt(at.x, cell.y + above), cell.h * 0.265);
        let style = bold(PageCaps::ROW, Theme::WHITE);
        ui.canvas.text_fitted(at, style, cell.w - 6.0, name);
        ui.hit(cell, act);
    }
}

/// The tab itself, as it is at the right of a panel.
pub(crate) fn side_tab(c: &mut Canvas<'_>, cell: Rect, front: bool) {
    let [left, right] = [cell.x, cell.right()];
    let [top, foot] = [cell.y, cell.bottom()];
    // Its right side has the light.
    let lit = cell.w * 0.45;
    let side = Rect::new(right - lit, top + 1.0, lit - 1.0, cell.h - 2.0);
    c.placed(pt(side.x, side.bottom()), -FRAC_PI_2, |c| {
        let turned = Rect::new(0.0, 0.0, side.h, side.w);
        c.shade(turned, Theme::WINDOW, LIT_SIDE);
    });
    let corner = [
        pt(right - CORNER, top),
        pt(right - CORNER * 0.3, top + CORNER * 0.3),
        pt(right, top + CORNER),
        pt(right, foot - CORNER),
        pt(right - CORNER * 0.3, foot - CORNER * 0.3),
        pt(right - CORNER, foot),
    ];
    if !front {
        let edge = [&[pt(left + 1.5, top)][..], &corner, &[pt(left + 1.5, foot)]].concat();
        c.fill(Rect::new(left, top, cell.w - lit, cell.h), Theme::WINDOW);
        c.path(&edge, 2.5, BEHIND);
        return;
    }
    // The line of the panel turns into the edge of the tab.
    let open = Rect::new(left - 2.0, top - CORNER, 4.0, cell.h + 2.0 * CORNER);
    c.fill(open, Theme::WINDOW);
    c.fill(Rect::new(left, top, cell.w - lit, cell.h), Theme::WINDOW);
    let from = [
        pt(left, top - CORNER),
        pt(left + CORNER * 0.3, top - CORNER * 0.3),
        pt(left + CORNER, top),
    ];
    let back = [
        pt(left + CORNER, foot),
        pt(left + CORNER * 0.3, foot + CORNER * 0.3),
        pt(left, foot + CORNER),
    ];
    let [upper, lower] = LIGHT;
    c.shade(
        Rect::new(right - 6.5, top + 2.5, 5.0, cell.h - 5.0),
        upper,
        lower,
    );
    c.path(&[&from[..], &corner, &back].concat(), 2.5, Theme::FRAME);
}
