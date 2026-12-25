//! A box with an arrow at each side, which turns through several things.

use sim_glass::{ButtonLook, Rect, Rgba8, Theme, Ui, pt};

use super::super::act::Act;

/// The ground of an arrow that leads nowhere, and the arrow on it.
const STILL: [Rgba8; 2] = [Rgba8::rgb(72, 75, 78), Rgba8::rgb(118, 121, 124)];
/// How far the lines beside the arrows are from the edge of the box, pixels.
const SHORT: f32 = 4.0;

/// Draws it over `rect` with the arrows `side_w` wide, each of which does what `turns` has
/// for it, and returns what is between them.
pub(crate) fn turning(
    ui: &mut Ui<'_, '_, Act>,
    rect: Rect,
    side_w: f32,
    turns: [Option<Act>; 2],
) -> Rect {
    ui.button_body(rect, ButtonLook::default());
    let [still, faint] = STILL;
    for (act, side) in turns.into_iter().zip([-1.0_f32, 1.0]) {
        let at = pt(
            rect.centre().x + side * (rect.w - side_w) / 2.0,
            rect.centre().y,
        );
        let cell = Rect::centred(at, side_w, rect.h);
        if act.is_none() {
            let ground = Rect::centred(at, side_w - 3.0, rect.h - 3.0);
            ui.canvas.rounded(ground, 3.0, Some(still), None);
        }
        let edge = at.x - side * side_w / 2.0;
        let line = [pt(edge, rect.y + SHORT), pt(edge, rect.bottom() - SHORT)];
        ui.canvas.path(&line, 2.0, Theme::EDGE);
        let arrow = [
            pt(at.x + side * 5.0, at.y),
            pt(at.x - side * 5.0, at.y - 9.0),
            pt(at.x - side * 5.0, at.y + 9.0),
        ];
        let colour = if act.is_some() { Theme::GREEN } else { faint };
        ui.canvas.polygon(&arrow, colour);
        if let Some(act) = act {
            ui.hit(cell, act);
        }
    }
    Rect::centred(rect.centre(), rect.w - 2.0 * side_w, rect.h)
}
