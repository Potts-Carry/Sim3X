//! The bar under a page: its name, and those of the others with the present one lit.

use sim_glass::{Canvas, PageCaps, Point, Rect, Rgba8, Theme, Ui, pt};

use super::super::View;
use super::super::act::{Act, Page, Popup};
use super::super::state::page_names;
use super::super::style::bold;
use super::super::symbols;

/// Its ground under the upper edge, and at the foot.
const GROUND: [Rgba8; 2] = [Rgba8::rgb(60, 60, 60), Theme::BLACK];
/// Its upper edge, and the line between the name and the list.
const LINE: Rgba8 = Rgba8::rgb(118, 127, 132);
/// The ground of the lit name, and its letters.
const LIT: [Rgba8; 2] = [Rgba8::rgb(2, 196, 253), Rgba8::rgb(16, 130, 255)];
const LIT_INK: Rgba8 = Rgba8::rgb(8, 48, 72);
/// Between two names of the list.
const BETWEEN: f32 = 11.0;
/// What an arrow at an end of the list takes.
const ARROW_W: f32 = 12.0;
/// What the names after the present one keep of the list while there are so many.
const FOLLOWING: f32 = 112.0;
/// Width of the line round the list.
const FRAME: f32 = 2.0;
/// The most the names take. Longer lists move beneath the arrows.
const LIST_W: f32 = 371.0;
/// Half the height of the page's symbol, and from the symbol to the name.
const SYMBOL: [f32; 2] = [13.0, 8.0];
/// Half the width of the three symbols of the page of a waypoint.
const THREE_SYMBOLS: f32 = 19.0;

/// Draws it.
pub(super) fn draw(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, bar: Rect) {
    let [top, foot] = GROUND;
    ui.canvas.shade(bar, top, foot);
    ui.canvas.fill(Rect::new(bar.x, bar.y, bar.w, 1.0), LINE);
    ui.hit(bar, Act::Open(Popup::SelectPage));
    let now = view.state.page;
    let [name, _] = page_names(now);
    let white = bold(PageCaps::ROW, Theme::WHITE);
    let [half, apart] = SYMBOL;
    let beside = if now == Page::Waypoint {
        THREE_SYMBOLS
    } else {
        half
    };
    let named = 2.0 * beside + apart + ui.canvas.width(white, name);
    let list = list(ui, view, bar, bar.w - named - 28.0);
    let line = list.x - 2.0 * FRAME;
    ui.canvas
        .fill(Rect::new(line, bar.y + 1.0, 1.0, bar.h - 2.0), LINE);
    // The name stands in the middle of what the list leaves.
    let left = (bar.x + line - named) / 2.0;
    let y = bar.centre().y;
    symbols::page(ui.canvas, pt(left + beside, y), half, now);
    let at = pt(left + 2.0 * beside + apart, y);
    ui.canvas.text(at, white.left(), name);
}

/// The names of the pages at the right end of `bar`, in no more than `room`. Gives the place
/// they take.
fn list(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, bar: Rect, room: f32) -> Rect {
    let now = view.state.page;
    let pages = view.state.pages(view.suite);
    let white = bold(PageCaps::ROW, Theme::WHITE);
    let widths: Vec<f32> = pages
        .iter()
        .map(|page| ui.canvas.width(white, page_names(*page)[1]) + BETWEEN)
        .collect();
    let whole: f32 = widths.iter().sum();
    let wide = whole.min(room.min(LIST_W));
    let right = bar.right() - 1.0 - FRAME;
    let place = Rect::new(right - wide, bar.y + 4.0, wide, bar.h - 8.0);
    let at = pages.iter().position(|page| *page == now).unwrap_or(0);
    let through: f32 = widths.iter().take(at + 1).sum();
    let moved = (through + FOLLOWING - wide).clamp(0.0, whole - wide);
    let more = [moved > 0.0, moved < whole - wide];
    let [before, after] = more.map(|more| if more { ARROW_W } else { 0.0 });
    let seen = Rect::new(place.x + before, place.y, wide - before - after, place.h);
    ui.clip(seen, |ui| {
        let mut x = place.x - moved;
        for (page, wide) in pages.iter().zip(&widths) {
            let cell = Rect::new(x, place.y, *wide, place.h);
            let mut style = white;
            if *page == now {
                let [top, foot] = LIT;
                ui.canvas.shade(cell, top, foot);
                style = bold(PageCaps::ROW, LIT_INK);
            }
            if cell.right() > seen.x && cell.x < seen.right() {
                let at = pt(cell.centre().x, bar.centre().y);
                ui.canvas.text(at, style, page_names(*page)[1]);
            }
            x += wide;
        }
    });
    let y = bar.centre().y;
    let ends = [pt(place.x + 5.5, y), pt(place.right() - 5.5, y)];
    for ((more, at), side) in more.into_iter().zip(ends).zip([-1.0, 1.0]) {
        if more {
            arrow(ui.canvas, at, side);
        }
    }
    // A knob turns the pages while no window is open.
    let edge = if view.state.popups.is_empty() {
        Theme::FOCUS
    } else {
        LINE
    };
    ui.canvas.frame(place.inset(-FRAME / 2.0), FRAME, edge);
    place
}

/// The arrow that says there are more pages on that side.
fn arrow(c: &mut Canvas<'_>, at: Point, side: f32) {
    let shape = [
        pt(at.x + side * 5.0, at.y),
        pt(at.x - side * 4.5, at.y - 6.0),
        pt(at.x - side * 4.5, at.y + 6.0),
    ];
    c.polygon(&shape, Rgba8::rgb(186, 234, 226));
}
