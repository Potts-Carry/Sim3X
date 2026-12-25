//! The aircraft symbol that the pitch is read at.

use sim_glass::{Point, Rgba8, Theme, Ui, pt};

use super::super::act::Act;

/// The side of the symbol that lies in shadow.
const SHADED: Rgba8 = Rgba8::rgb(132, 124, 38);
/// How wide its dark edge is, pixels.
const EDGE_PX: f32 = 1.2;

/// The aircraft: two wedges below the centre and a bar at each side.
pub(super) fn draw(ui: &mut Ui<'_, '_, Act>, at: Point) {
    let canvas = &mut *ui.canvas;
    for side in [-1.0_f32, 1.0] {
        let place = |across: f32, down: f32| pt(at.x + side * across, at.y + down);
        let (tip, ridge, root) = (place(88.0, 30.0), place(62.0, 30.0), place(49.0, 30.0));
        canvas.polygon(&[at, tip, ridge], Theme::YELLOW);
        canvas.polygon(&[at, ridge, root], SHADED);
        canvas.outline(&[at, tip, root], EDGE_PX, Theme::BLACK);
        let half = |down: f32| {
            [
                place(110.5, 0.0),
                place(110.5, down * 0.45),
                place(113.5, down),
                place(139.0, down),
                place(139.0, 0.0),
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
