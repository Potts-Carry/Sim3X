//! A button of several parts, each with a lamp: that of what is chosen is lit.

use sim_glass::{ButtonLook, PageCaps, Rect, Theme, Ui, pt};

use super::super::act::Act;

/// Draws a button over `place` with a part for each of `parts`: its name, whether it is
/// what is chosen, and what touching it does.
pub(crate) fn parts(ui: &mut Ui<'_, '_, Act>, place: Rect, parts: &[(&str, bool, Act)]) {
    let look = ButtonLook::default().sized(PageCaps::ROW);
    ui.button_body(place, look);
    for (index, (name, chosen, act)) in parts.iter().enumerate() {
        let part = place.cell([parts.len(), 1], [index, 0], 0.0);
        ui.switch(part, name, *chosen, look, act.clone());
        if index > 0 {
            let joint = [pt(part.x, part.y + 5.0), pt(part.x, part.bottom() - 5.0)];
            ui.canvas.path(&joint, 1.5, Theme::EDGE);
        }
    }
}
