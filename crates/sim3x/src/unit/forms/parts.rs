//! Buttons of several parts: with a lamp each, of which that of what is chosen is lit, or with
//! something else to do for each.

use sim_glass::{ButtonLook, PageCaps, Rect, Theme, Ui, pt};

use super::super::act::Act;
use super::measured::{measured_beneath, measured_within};

/// Draws a button over `place` with a part for each of `parts`: its name, whether it is
/// what is chosen, and what touching it does.
pub(crate) fn parts(ui: &mut Ui<'_, '_, Act>, place: Rect, parts: &[(&str, bool, Act)]) {
    let look = ButtonLook::default().sized(PageCaps::ROW);
    ui.button_body(place, look);
    for (index, (name, chosen, act)) in parts.iter().enumerate() {
        let part = place.cell([parts.len(), 1], [index, 0], 0.0);
        ui.switch(part, name, *chosen, look, act.clone());
        if index > 0 {
            joint(ui, part);
        }
    }
}

/// The line between `part` and the one before it.
fn joint(ui: &mut Ui<'_, '_, Act>, part: Rect) {
    let ends = [pt(part.x, part.y + 5.0), pt(part.x, part.bottom() - 5.0)];
    ui.canvas.path(&ends, 1.5, Theme::EDGE);
}

/// What a part of a button says.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Face<'a> {
    /// What it does.
    Named(&'a str),
    /// A figure and its unit.
    Figure(&'a str, &'a str),
    /// A name over a figure and its unit.
    Set(&'a str, (&'a str, &'a str)),
}

/// A part of a button that does something else than the others.
#[derive(Debug, Clone)]
pub(crate) struct Part<'a> {
    /// Its width, pixels.
    pub(crate) wide: f32,
    pub(crate) face: Face<'a>,
    /// Whether it does anything now.
    pub(crate) enabled: bool,
    pub(crate) act: Act,
}

/// Draws a button over `place` of `parts` side by side.
pub(crate) fn joined<const N: usize>(ui: &mut Ui<'_, '_, Act>, place: Rect, parts: [Part<'_>; N]) {
    let mut left = place.x;
    for (
        index,
        Part {
            wide,
            face,
            enabled,
            act,
        },
    ) in parts.into_iter().enumerate()
    {
        let look = ButtonLook::default().sized(PageCaps::ROW).enabled(enabled);
        let part = Rect::new(left, place.y, wide, place.h);
        left += wide;
        ui.clip(part, |ui| ui.button_body(place, look));
        let style = if enabled {
            look.text
        } else {
            look.text.coloured(Theme::DISABLED)
        };
        match face {
            Face::Named(name) => ui.lines(part.inset(4.0), name, style),
            Face::Figure(figure, unit) => {
                measured_within(ui, part.centre(), style, wide - 12.0, (figure, unit));
            }
            Face::Set(name, figure) => measured_beneath(ui, part, (name, figure), look),
        }
        if enabled {
            ui.hit(part, act);
        }
        if index > 0 {
            joint(ui, part);
        }
    }
}
