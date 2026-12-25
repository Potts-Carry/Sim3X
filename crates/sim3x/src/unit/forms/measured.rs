//! Figures with their units, as pages letter them.

use sim_glass::{Align, PageCaps, Point, Text, Ui, pt};

use super::super::act::Act;

/// The two letters of a unit that stands on its side beside a figure, the first over the
/// second, and their height: capitals only beneath the degree sign.
fn stacked(unit: &str) -> Option<([char; 2], f32)> {
    let mut letters = unit.chars();
    let (first, second) = (letters.next()?, letters.next()?);
    if letters.next().is_some() {
        return None;
    }
    if first == '°' {
        return Some(([first, second], PageCaps::UNIT));
    }
    let lower = [first, second].map(|letter| letter.to_ascii_lowercase());
    Some((lower, PageCaps::FINE))
}

/// A figure that ends at `right`, with its unit after it: one of two letters stands on
/// its side, the first over the second.
pub(crate) fn measured(
    ui: &mut Ui<'_, '_, Act>,
    right: Point,
    style: Text,
    (text, unit): (&str, &str),
) {
    let Some((letters, cap)) = stacked(unit) else {
        let runs = [(style, text), (style.sized(PageCaps::UNIT), unit)];
        ui.canvas.runs(right, Align::Right, &runs);
        return;
    };
    let small = style.sized(cap);
    let wide = ui.canvas.width(small, "M");
    let middle = right.x - wide / 2.0;
    let apart = style.size * 0.32;
    for (letter, side) in letters.into_iter().zip([-1.0, 1.0]) {
        let at = pt(middle, right.y + side * apart);
        ui.canvas.text(at, small, letter.encode_utf8(&mut [0; 4]));
    }
    ui.canvas
        .text(pt(right.x - wide - 1.0, right.y), style.right(), text);
}

/// The same with its middle at `at`, the figure fitted to what the unit leaves of `width`.
pub(crate) fn measured_within(
    ui: &mut Ui<'_, '_, Act>,
    at: Point,
    style: Text,
    width: f32,
    (text, unit): (&str, &str),
) {
    let beside = match stacked(unit) {
        Some((_, cap)) => ui.canvas.width(style.sized(cap), "M") + 1.0,
        None => ui.canvas.width(style.sized(PageCaps::UNIT), unit),
    };
    let style = ui.canvas.fitting(style, width - beside, text);
    let whole = ui.canvas.width(style, text) + beside;
    measured(ui, pt(at.x + whole / 2.0, at.y), style, (text, unit));
}
