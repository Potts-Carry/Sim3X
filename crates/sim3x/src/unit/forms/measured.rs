//! Figures with their units, as pages letter them.

use sim_glass::{Align, ButtonLook, PageCaps, Point, Rect, Rgba8, Text, Theme, Ui, pt};

use super::super::act::Act;

/// Letters that reach up as far as a capital does.
const TALL: &str = "bdfhklt";

/// Between the two letters of a unit, so that they do not run together, pixels.
const APART: f32 = 1.2;

/// The two parts of a unit that stands on its side beside a figure, the first over the
/// second: the degree sign as a ring as large as a small letter, and capitals beneath it, the
/// halves of a day in capitals, or what flows over the time it takes.
fn stacked(unit: &str) -> Option<[String; 2]> {
    if unit == "GPH" {
        return Some(["gal", "hr"].map(str::to_owned));
    }
    let mut letters = unit.chars();
    let (first, second) = (letters.next()?, letters.next()?);
    if letters.next().is_some() {
        return None;
    }
    Some(if first == '°' {
        ["o".to_owned(), second.to_string()]
    } else if matches!(unit, "AM" | "PM") {
        [first, second].map(String::from)
    } else {
        [first, second].map(|letter| letter.to_ascii_lowercase().to_string())
    })
}

/// How wide the two are.
fn wide(ui: &mut Ui<'_, '_, Act>, small: Text, stacked: &[String; 2]) -> f32 {
    let letters = stacked.iter().map(|part| ui.canvas.width(small, part));
    let widest = letters.fold(0.0, f32::max);
    // A narrow letter has the room of a wide one, so that figures stand in a column.
    widest.max(ui.canvas.width(small, "M"))
}

/// How high the letters beside a figure are.
fn beside(style: Text) -> Text {
    style.sized(if style.size > PageCaps::LABEL {
        PageCaps::UNIT
    } else {
        PageCaps::FINE
    })
}

/// A figure that ends at `right`, with its unit after it, run by run: a unit of two letters
/// stands on its side, the first over the second, as high together as the figure. A longer
/// one stands on the line the figure stands on.
fn runs(
    ui: &mut Ui<'_, '_, Act>,
    right: Point,
    style: Text,
    (text, unit): (&str, &str),
) -> Vec<(Point, Text, String)> {
    let Some(parts) = stacked(unit) else {
        let small = style.sized(PageCaps::UNIT).right();
        let unit = if unit == "UTC" {
            unit.to_owned()
        } else {
            unit.to_lowercase()
        };
        let wide = ui.canvas.width(small, &unit);
        let foot = pt(right.x, right.y + (style.size - small.size) / 2.0);
        return vec![
            (foot, small, unit),
            (pt(right.x - wide, right.y), style.right(), text.to_owned()),
        ];
    };
    let small = Text {
        align: Align::Centre,
        ..beside(style)
    };
    let wide = wide(ui, small, &parts);
    let [upper, lower] = parts;
    let middle = right.x - wide / 2.0;
    // From the top of a capital to where the letter begins.
    let drop = |part: &str| {
        let up = |letter: char| TALL.contains(letter) || letter.is_uppercase();
        let tall = part.contains(up);
        if tall { 0.0 } else { small.size * 0.25 }
    };
    // Beside small figures the two need more than the height of those.
    let both = 2.0 * small.size - drop(&upper) - drop(&lower) + APART;
    let reach = (style.size.max(both) - small.size) / 2.0;
    let drop = drop(&upper);
    let figure = pt(right.x - wide - 1.0, right.y);
    vec![
        (pt(middle, right.y - reach - drop), small, upper),
        (pt(middle, right.y + reach), small, lower),
        (figure, style.right(), text.to_owned()),
    ]
}

/// A figure that ends at `right`, with its unit after it.
pub(crate) fn measured(ui: &mut Ui<'_, '_, Act>, right: Point, style: Text, figure: (&str, &str)) {
    for (at, style, text) in runs(ui, right, style, figure) {
        ui.canvas.text(at, style, &text);
    }
}

/// The same with an edge, so that it reads over anything.
pub(crate) fn rimmed_measured(
    ui: &mut Ui<'_, '_, Act>,
    right: Point,
    style: Text,
    rim: (f32, Rgba8),
    figure: (&str, &str),
) {
    for (at, style, text) in runs(ui, right, style, figure) {
        ui.canvas.rimmed_text(at, style, rim, &text);
    }
}

/// How much of the width the unit takes.
fn after(ui: &mut Ui<'_, '_, Act>, style: Text, unit: &str) -> f32 {
    match stacked(unit) {
        Some(parts) => wide(ui, beside(style), &parts) + 1.0,
        None => {
            let unit = if unit == "UTC" {
                unit.to_owned()
            } else {
                unit.to_lowercase()
            };
            ui.canvas.width(style.sized(PageCaps::UNIT), &unit)
        }
    }
}

/// How wide a figure is with its unit.
pub(crate) fn measured_width(
    ui: &mut Ui<'_, '_, Act>,
    style: Text,
    (text, unit): (&str, &str),
) -> f32 {
    ui.canvas.width(style, text) + after(ui, style, unit)
}

/// The same beginning at `left`. Returns where it ends.
pub(crate) fn measured_from(
    ui: &mut Ui<'_, '_, Act>,
    left: Point,
    style: Text,
    (text, unit): (&str, &str),
) -> f32 {
    let right = left.x + measured_width(ui, style, (text, unit));
    measured(ui, pt(right, left.y), style, (text, unit));
    right
}

/// The same with its middle at `at`, the figure fitted to what the unit leaves of `width`.
pub(crate) fn measured_within(
    ui: &mut Ui<'_, '_, Act>,
    at: Point,
    style: Text,
    width: f32,
    (text, unit): (&str, &str),
) {
    let beside = after(ui, style, unit);
    let style = ui.canvas.fitting(style, width - beside, text);
    let whole = ui.canvas.width(style, text) + beside;
    measured(ui, pt(at.x + whole / 2.0, at.y), style, (text, unit));
}

/// The figure and the unit of `shown`, where that has a unit that is lettered beside it.
fn figure(shown: &str) -> Option<(&str, &str)> {
    let ends = [("nm", "NM"), (" KT", "KT"), (" GPH", "GPH")];
    let mut figures = ends.into_iter();
    figures.find_map(|(end, unit)| Some((shown.strip_suffix(end)?, unit)))
}

/// What a button or a line stands at, with its middle at `at`: words, or a figure with its
/// unit on its side.
pub(crate) fn written(ui: &mut Ui<'_, '_, Act>, at: Point, style: Text, width: f32, shown: &str) {
    match figure(shown) {
        Some(figure) => measured_within(ui, at, style, width, figure),
        None => ui.canvas.text_fitted(at, style, width, shown),
    }
}

/// A button that says what is set.
pub(crate) fn valued(
    ui: &mut Ui<'_, '_, Act>,
    place: Rect,
    shown: &str,
    look: ButtonLook,
    act: Act,
) {
    if figure(shown).is_some() {
        ui.button(place, "", look, act);
        written(ui, place.centre(), look.text, place.w - 12.0, shown);
    } else {
        ui.button(place, shown, look, act);
    }
}

/// A button with a name over what is set.
pub(crate) fn setting(
    ui: &mut Ui<'_, '_, Act>,
    place: Rect,
    [name, shown]: [&str; 2],
    look: ButtonLook,
    act: Act,
) {
    ui.setting(place, name, "", look, act);
    let lower = beneath_name(place);
    let style = of_value(look);
    written(ui, lower.centre(), style, lower.w, shown);
}

/// A button with a name over a figure and its unit.
pub(crate) fn measured_setting(
    ui: &mut Ui<'_, '_, Act>,
    place: Rect,
    (name, figure): (&str, (&str, &str)),
    look: ButtonLook,
    act: Act,
) {
    ui.button_body(place, look);
    measured_beneath(ui, place, (name, figure), look);
    if look.enabled {
        ui.hit(place, act);
    }
}

/// What such a button has on its body, for one that shares its body with others.
pub(crate) fn measured_beneath(
    ui: &mut Ui<'_, '_, Act>,
    place: Rect,
    (name, figure): (&str, (&str, &str)),
    look: ButtonLook,
) {
    let [upper, lower] = Ui::<Act>::name_and_value(place);
    let named = if look.enabled {
        look.text
    } else {
        look.text.coloured(Theme::DISABLED)
    };
    ui.canvas.text_fitted(upper.centre(), named, upper.w, name);
    measured_within(ui, lower.centre(), of_value(look), lower.w, figure);
}

/// How what is set is lettered on a button.
const fn of_value(look: ButtonLook) -> Text {
    let colour = if look.enabled {
        Theme::CYAN
    } else {
        Theme::DISABLED
    };
    look.text.coloured(colour)
}

/// Where a button that says what is set has it.
fn beneath_name(place: Rect) -> Rect {
    let [_, value] = Ui::<Act>::name_and_value(place);
    value
}
