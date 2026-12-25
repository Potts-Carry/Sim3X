//! The products of the weather, one tab beneath the other at the side of the page.

use sim_glass::{Canvas, FaceId, PageCaps, Rect, Text, Theme, Ui, pt};

use super::super::super::View;
use super::super::super::act::{Act, ListId, Tabs};
use super::super::super::forms;
use super::super::super::state::State;
use super::super::super::style::bold;
use super::product::Product;
use super::{signs, sky};

/// Width of the column, pixels.
pub(super) const WIDE: f32 = 87.5;
/// Tabs in sight at a time.
const IN_SIGHT: usize = 5;
/// Room for the arrow above the tabs and for the one beneath them, and between two tabs,
/// pixels.
const ENDS: f32 = 24.5;
const APART: f32 = 10.0;
/// How far a finger draws the column from one tab to the next, pixels.
const STEP: f32 = 122.0;
/// How far a sign, a name of one line and the two lines of the others are beneath the top of
/// a tab, pixels.
const SIGN: f32 = 44.0;
const ALONE: [f32; 1] = [85.5];
const TWO: [f32; 2] = [74.5, 96.5];

/// The first of the tabs in sight.
fn first(state: &State) -> usize {
    let first = (state.scroll(ListId::Products) / STEP).round();
    (first.max(0.0) as usize).min(Product::ALL.len() - IN_SIGHT)
}

/// Brings the product `index`, which is now shown, in sight.
pub(crate) fn turned_to_product(state: &mut State, index: usize) {
    let first = first(state).clamp((index + 1).saturating_sub(IN_SIGHT), index);
    state.scrolls.insert(ListId::Products, first as f32 * STEP);
}

/// The product after the one that is shown, the first after the last.
pub(crate) fn next_product(state: &State) -> usize {
    (state.tab(Tabs::Weather) + 1) % Product::ALL.len()
}

/// Five of the tabs, the one of the product that is shown in front, open to the map. A
/// finger draws the others in sight; so do the arrows, which are lit where there are more.
pub(super) fn draw(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, side: Rect) {
    ui.canvas.fill(side, Theme::BENEATH);
    ui.canvas
        .fill(Rect::new(side.x, side.y, 2.5, side.h), Theme::FRAME);
    let hidden = Product::ALL.len() - IN_SIGHT;
    let down = Act::Scroll(ListId::Products, (hidden as f32 * STEP) as u32);
    ui.hit(side, down);
    let (chosen, first) = (sky::chosen(view), first(view.state));
    let pitch = (side.h - 2.0 * ENDS + APART) / IN_SIGHT as f32;
    let in_sight = Product::ALL.iter().enumerate().skip(first).take(IN_SIGHT);
    for (place, (index, product)) in in_sight.enumerate() {
        let y = side.y + ENDS + place as f32 * pitch;
        let cell = Rect::new(side.x + 1.25, y, side.w - 1.25, pitch - APART);
        forms::side_tab(ui.canvas, cell, *product == chosen);
        contents(ui.canvas, cell, *product);
        ui.hit(cell, Act::Tab(Tabs::Weather, index));
    }
    let before = first.checked_sub(1);
    let after = Some(first + IN_SIGHT).filter(|next| *next < Product::ALL.len());
    for (down, y, tab) in [
        (-1.0, side.y + 10.0, before),
        (1.0, side.bottom() - 9.0, after),
    ] {
        let at = pt(side.centre().x + 1.0, y);
        let arrow = [
            pt(at.x - 8.5, at.y - down * 4.3),
            pt(at.x + 8.5, at.y - down * 4.3),
            pt(at.x, at.y + down * 4.3),
        ];
        let colour = if tab.is_some() {
            Theme::GREEN
        } else {
            Theme::DISABLED
        };
        ui.canvas.polygon(&arrow, colour);
        if let Some(tab) = tab {
            let place = Rect::centred(at, side.w - 4.0, 20.0);
            ui.hit(place, Act::Tab(Tabs::Weather, tab));
        }
    }
}

/// The sign of a product and its name beneath.
fn contents(c: &mut Canvas<'_>, cell: Rect, product: Product) {
    let x = cell.centre().x;
    signs::draw(c, product, pt(x, cell.y + SIGN));
    let style = bold(PageCaps::ROW, Theme::WHITE);
    let lines = || product.label().lines();
    let places: &[f32] = if lines().count() == 1 { &ALONE } else { &TWO };
    let wide = cell.w - 7.0;
    for (line, down) in lines().zip(places) {
        // A name that is too long has narrower letters, as high as the others.
        let is_long = c.width(style, line) > wide;
        let narrow = Text {
            face: FaceId::Condensed,
            ..style
        };
        let style = if is_long { narrow } else { style };
        c.text_fitted(pt(x, cell.y + down), style, wide, line);
    }
}
