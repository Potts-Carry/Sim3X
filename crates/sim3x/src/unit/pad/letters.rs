//! The keypad with letters.

use sim_glass::{PageCaps, Rect, Theme, Ui, pt};

use sim3x_avionics::navdata::NavPoint;

use super::super::View;
use super::super::act::{Act, Entry, KeyCap, Pad, Popup};
use super::super::style::bold;
use super::super::symbols::{self, Ground};
use super::keys::{Sign, key};
use super::{caps, names, plate};

/// Size of the window.
pub(super) const WINDOW: [f32; 2] = [549.0, 542.0];

/// Draws the keypad inside `window`.
pub(super) fn draw(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, pad: &Pad, window: Rect) {
    ui.window(window, names::title(&pad.entry), Some(Act::Nothing));
    let back = window.part([460.0, 28.5], [82.0, 68.0]);
    key(ui, back, Sign::Backspace, Act::Key(KeyCap::Backspace));
    let mut left = 8.0;
    if let Entry::Point(what) = &pad.entry {
        let find = window.part([left, 28.5], [68.0, 68.0]);
        key(ui, find, Sign::Find, Act::Open(Popup::Find(*what)));
        left = 91.5;
    }
    field(
        ui,
        view,
        pad,
        window.part([left, 31.0], [444.5 - left, 34.0]),
    );
    caps::letter_keys(ui, view.suite, window);
    let cancel = window.part([8.0, 467.0], [102.0, 68.0]);
    key(ui, cancel, Sign::Cancel, Act::Close);
    let enter = window.part([440.0, 467.0], [101.0, 68.0]);
    key(ui, enter, Sign::Enter, Act::Key(KeyCap::Enter));
}

/// What is being typed in its `line`, and the point an identifier means.
fn field(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, pad: &Pad, line: Rect) {
    ui.canvas.fill(line, plate::PLATE);
    let style = bold(PageCaps::VALUE, Theme::CYAN).left();
    let from = pt(line.x + 9.0, line.centre().y);
    let parts = plate::written(pad, view.suite);
    let end = plate::typed(ui, pad, parts, from, (style, None));
    if !matches!(pad.entry, Entry::Point(_)) || pad.typed.is_empty() {
        return;
    }
    // The points the identifier may mean, the likeliest first.
    let predicted = view.cache.matches.first();
    // What the database completes is lettered dimmer than what was typed.
    let rest = predicted.and_then(|point| point.ident.strip_prefix(pad.typed.as_str()));
    if let Some(rest) = rest {
        let dim = style.coloured(Theme::with_alpha(Theme::CYAN, 130));
        ui.canvas.text(pt(end, from.y), dim, rest);
    }
    meant(ui, view, predicted, line);
}

/// The point the identifier in `line` most likely means: its symbol at the end, its name
/// beneath.
fn meant(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, point: Option<&NavPoint>, line: Rect) {
    let beneath = pt(line.x + 4.0, line.bottom() + 15.0);
    let Some(point) = point else {
        let style = bold(PageCaps::ROW, Theme::LABEL).left();
        ui.canvas.text(beneath, style, "No matches found");
        return;
    };
    let place = (pt(line.right() - 18.0, line.centre().y), 9.0);
    symbols::known(ui.canvas, view.db, place, point, Ground::Coloured);
    let name = format!("{}  {}", point.name, point.region);
    let style = bold(PageCaps::ROW, Theme::WHITE).left();
    ui.canvas.text_fitted(beneath, style, line.w - 8.0, &name);
}
