//! What the colours of the terrain mean.

use sim_glass::{Align, PageCaps, Rect, Theme, Ui, pt};

use super::super::super::View;
use super::super::super::act::Act;
use super::super::super::style::bold;
use super::super::layers::{self, Bands};

/// Height of a colour, pixels.
const STEP: f32 = 17.0;
/// Width of the box, pixels.
const WIDE: f32 = 74.0;
/// Height of its head, pixels.
const HEAD: f32 = 20.0;
/// Between the colours of heights and that of ground whose height is not known, which is no
/// step of theirs, pixels.
const APART: f32 = 4.0;

/// How much of a map's foot the scale takes, with the gap beneath it.
pub(crate) fn height(view: &View<'_>) -> f32 {
    let steps = Bands::steps(view.suite).len() + 1;
    HEAD + STEP * (steps + 1) as f32 + APART + 8.0
}

/// The heights above the aircraft from which on terrain has a colour, and the colour of ground
/// that is not known, in the lower left of `rect` above its `foot`. It is crossed out while
/// nothing is coloured after them.
pub(crate) fn draw(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, rect: Rect, foot: f32) {
    let steps = Bands::steps(view.suite);
    let tall = height(view) - 6.0;
    let plate = Rect::new(rect.x + 4.0, rect.bottom() - foot - tall - 4.0, WIDE, tall);
    ui.canvas.fill(plate, Theme::BLACK);
    ui.canvas.frame(plate, 1.0, Theme::LABEL);
    let title = pt(plate.centre().x, plate.y + 10.0);
    ui.canvas
        .text(title, bold(PageCaps::SMALL, Theme::WHITE), "Scale");
    let mut swatch = |y: f32, colour| {
        let swatch = Rect::new(plate.right() - 16.0, y, 13.0, STEP);
        ui.canvas.fill(swatch, colour);
        ui.canvas.frame(swatch, 1.0, Theme::LABEL);
    };
    let colours = steps.iter().rev().map(|(colour, _)| *colour);
    for (index, colour) in (0_u8..).zip(colours.chain([Theme::BLACK])) {
        swatch(plate.y + HEAD + f32::from(index) * STEP, colour);
    }
    let unknown = plate.bottom() - 2.0 - STEP;
    swatch(unknown, layers::NOT_COVERED);
    let at = pt(plate.right() - 19.0, unknown + STEP / 2.0);
    let style = bold(PageCaps::SMALL, Theme::WHITE).right();
    ui.canvas.text(at, style, "No Data");
    for (index, (_, above)) in (1_u8..).zip(steps.iter().rev()) {
        // Written at the edge the colour begins at.
        let at = pt(
            plate.right() - 19.0,
            plate.y + HEAD + f32::from(index) * STEP,
        );
        let runs = [
            (bold(PageCaps::SMALL, Theme::WHITE), format!("{above:+.0}")),
            (bold(PageCaps::FINE, Theme::WHITE), "FT".to_owned()),
        ];
        let runs = runs.each_ref().map(|(style, text)| (*style, text.as_str()));
        ui.canvas.runs(at, Align::Right, &runs);
    }
    if Bands::of(view.suite).is_none() {
        layers::crossed(ui.canvas, plate, 2.4);
    }
}
