//! The rows of a page of the setup: a frame round each setting, with its name at the left
//! and what it is changed with at the right.

use sim_glass::{ButtonLook, PageCaps, Rect, Theme, Ui, pt};

use super::super::super::act::{Act, Popup};
use super::super::super::forms::{self, LINE_GAP, Row};
use super::super::super::state::State;
use super::super::super::style::bold;

/// How far the rows begin beneath the title, how far each is from the sides of the page,
/// and from one to the next, pixels.
const DOWN: f32 = 5.0;
const ASIDE: [f32; 2] = [7.0, 7.0];
const PITCH: f32 = 124.0;
/// Size of what a setting is changed with, and how far it is from the right end of its row
/// and beneath its top.
const FIELD: [f32; 2] = [265.0, 80.0];
const FROM: [f32; 2] = [9.0, 18.0];
/// How far a name begins from the left end of its row.
const NAME: f32 = 10.0;

/// Draws `rows` as a list in `body`, all that lies beneath the title of the page.
pub(super) fn draw(ui: &mut Ui<'_, '_, Act>, state: &State, body: Rect, rows: &[Row]) {
    let (_, window) = body.split_top(DOWN);
    forms::kept(
        ui,
        state,
        (window, ASIDE, PITCH),
        rows.len(),
        |ui, index, cell| {
            if let Some(row) = rows.get(index) {
                setting(ui, cell, row);
            }
        },
    );
}

fn setting(ui: &mut Ui<'_, '_, Act>, cell: Rect, row: &Row) {
    let [wide, tall] = FIELD;
    let [aside, down] = FROM;
    let field = Rect::new(cell.right() - aside - wide, cell.y + down, wide, tall);
    let across = Rect::new(cell.x + aside, field.y, cell.w - 2.0 * aside, tall);
    let look = ButtonLook::default().sized(PageCaps::ROW);
    let style = bold(PageCaps::ROW, Theme::WHITE);
    match row {
        Row::Button(name, act) => ui.button(across, name, look, act.clone()),
        Row::Lamp(name, on, act) => ui.toggle(across, name, *on, look, act.clone()),
        Row::Value(name, shown, act) => {
            named(ui, cell, name);
            if matches!(act, Act::Open(Popup::Choices(_) | Popup::Field(_))) {
                forms::drop_down(ui, field, shown, act.clone());
            } else {
                forms::valued(ui, field, shown, look, act.clone());
            }
        }
        Row::Switch(name, on, act) => {
            named(ui, cell, name);
            // Only what it is not can be chosen.
            let turns = |wanted: bool| {
                if *on == wanted {
                    Act::Nothing
                } else {
                    act.clone()
                }
            };
            let parts = [("Off", !on, turns(false)), ("On", *on, turns(true))];
            forms::parts(ui, field, &parts);
        }
        Row::Fact(name, shown) => {
            named(ui, cell, name);
            ui.canvas.text_fitted(field.centre(), style, field.w, shown);
        }
        Row::Buttons(name, buttons) => {
            named(ui, cell, name);
            let parts: Vec<_> = buttons
                .iter()
                .map(|(name, lit, act)| (name.as_str(), *lit, act.clone()))
                .collect();
            forms::parts(ui, field, &parts);
        }
        Row::Steps(name, shown, acts, act) => {
            named(ui, cell, name);
            let [less, more] = &**acts;
            forms::steps(ui, field, shown, [less, more], act.as_ref());
        }
        Row::Slider(name, slider, at) => {
            named(ui, cell, name);
            forms::draw_slider(ui, field, *slider, *at);
        }
    }
}

/// Letters `name` at the left of its row, in as many lines as it takes.
fn named(ui: &mut Ui<'_, '_, Act>, cell: Rect, name: &str) {
    let style = bold(PageCaps::ROW, Theme::WHITE).left();
    let room = cell.w - NAME - FIELD[0] - FROM[0] - 6.0;
    let lines = forms::wrapped(ui, style, room, name);
    let step = style.size + LINE_GAP;
    let first = cell.centre().y - (lines.len() as f32 - 1.0) * step / 2.0;
    for (index, line) in lines.iter().enumerate() {
        let at = pt(cell.x + NAME, first + index as f32 * step);
        ui.canvas.text_fitted(at, style, room, line);
    }
}
