//! The aircraft symbol that the pitch is read at.

use sim_glass::{Point, Rgba8, Theme, Ui, pt};

use super::super::act::Act;

/// The side of the symbol that lies in shadow.
const SHADED: Rgba8 = Rgba8::rgb(132, 124, 38);
/// How wide its dark edge is, pixels.
const EDGE_PX: f32 = 1.2;
/// Where the bar at a side begins and ends beside the centre, pixels: beside a page, and on
/// the full screen, where the tapes stand further out.
const BARS: [[f32; 2]; 2] = [[110.5, 139.0], [128.0, 164.5]];

/// The aircraft: two wedges below the centre and a bar at each side.
pub(super) fn draw(ui: &mut Ui<'_, '_, Act>, at: Point, wide: bool) {
    let [beside_a_page, full] = BARS;
    let [inner, outer] = if wide { full } else { beside_a_page };
    let canvas = &mut *ui.canvas;
    for side in [-1.0_f32, 1.0] {
        let place = |across: f32, down: f32| pt(at.x + side * across, at.y + down);
        let (tip, ridge, root) = (place(88.0, 30.0), place(62.0, 30.0), place(49.0, 30.0));
        canvas.polygon(&[at, tip, ridge], Theme::YELLOW);
        canvas.polygon(&[at, ridge, root], SHADED);
        canvas.outline(&[at, tip, root], EDGE_PX, Theme::BLACK);
        let half = |down: f32| {
            [
                place(inner, 0.0),
                place(inner, down * 0.45),
                place(inner + 3.0, down),
                place(outer, down),
                place(outer, 0.0),
            ]
        };
        let (upper, lower) = (half(-5.0), half(5.0));
        canvas.polygon(&upper, Theme::YELLOW);
        canvas.polygon(&lower, SHADED);
        let [_, a, b, c, _] = upper;
        let [_, f, e, d, _] = lower;
        canvas.outline(&[a, b, c, d, e, f], EDGE_PX, Theme::BLACK);
    }
}
