//! The button that splits or joins the screen.

use sim_glass::{ButtonLook, PageCaps, Point, Rect, Rgba8, Theme, Ui, pt};

use sim3x_avionics::suite::settings::Side;

use super::super::act::Act;
use super::super::style::bold;

/// The little screen on it, lit from above.
const GLASS: [f32; 2] = [40.0, 27.0];
const LIGHT: Rgba8 = Rgba8::rgb(214, 226, 230);
const SHADE: Rgba8 = Rgba8::rgb(128, 164, 180);
/// The line between the two pages on it.
const PARTING: Rgba8 = Rgba8::rgb(52, 92, 100);
const ARROW: Rgba8 = Rgba8::rgb(44, 168, 212);

/// Draws it: on a split screen the page that stays grows to both sides, and on a whole one
/// the other comes in from its `side`.
pub(super) fn button(ui: &mut Ui<'_, '_, Act>, area: Rect, side: Side, split: bool) {
    let rect = area.inset(3.0);
    ui.button_body(rect, ButtonLook::default());
    let centre = pt(rect.centre().x, area.y + 22.0);
    let [wide, high] = GLASS;
    let glass = Rect::centred(centre, wide, high);
    ui.canvas.shade(glass, LIGHT, SHADE);
    let name = if split {
        for toward in [-1.0, 1.0] {
            let tip = pt(centre.x + toward * (wide / 2.0 + 5.0), centre.y);
            arrow(ui, tip, toward);
        }
        "Full"
    } else {
        let toward = match side {
            Side::Left => 1.0,
            Side::Right => -1.0,
        };
        let parting = centre.x - toward * wide * 0.13;
        let [top, bottom] = [glass.y, glass.bottom()].map(|y| pt(parting, y));
        ui.canvas.line(top, bottom, 1.5, PARTING);
        arrow(ui, pt(parting + toward * 15.0, centre.y), toward);
        "Split"
    };
    let at = pt(rect.centre().x, area.y + 47.0);
    ui.canvas
        .text(at, bold(PageCaps::SMALL, Theme::WHITE), name);
    ui.hit(area, Act::ToggleSplit);
}

/// An arrow with a shaft, its point at `tip`.
fn arrow(ui: &mut Ui<'_, '_, Act>, tip: Point, toward: f32) {
    let back = tip.x - toward * 9.0;
    let head = [tip, pt(back, tip.y - 5.0), pt(back, tip.y + 5.0)];
    ui.canvas.polygon(&head, ARROW);
    let end = pt(back - toward * 6.0, tip.y);
    ui.canvas.line(end, pt(back, tip.y), 6.0, ARROW);
}
