//! The rows of a page that lists what is kept: flights, tracks and flight plans.

use sim_glass::{Rect, Rgba8, Ui};

use super::super::act::{Act, ListId};
use super::super::state::State;
use super::list;

/// How far the first row is beneath the top of the list, and room between two, pixels.
const DOWN: f32 = 6.0;
const APART: f32 = 8.0;
/// The line round a row.
const LINE: Rgba8 = Rgba8::rgb(75, 77, 79);

/// Draws `count` rows into `window`, `pitch` from one to the next, `aside` from its left and
/// its right side.
pub(crate) fn kept(
    ui: &mut Ui<'_, '_, Act>,
    state: &State,
    (window, [left, right], pitch): (Rect, [f32; 2], f32),
    count: usize,
    mut draw: impl FnMut(&mut Ui<'_, '_, Act>, usize, Rect),
) {
    let place = (ListId::Popup, window, pitch);
    list(ui, state, place, count, |ui, index, cell| {
        let row = Rect::new(
            window.x + left,
            cell.y + DOWN,
            window.w - left - right,
            pitch - APART,
        );
        ui.canvas.frame(row, 1.0, LINE);
        draw(ui, index, row);
    });
}
