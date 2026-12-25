//! A checklist.

use sim_glass::{ButtonLook, PageCaps, Rect, Rgba8, Theme, Ui, pt};

use sim3x_avionics::checklists::{CheckItem, Checklist};
use sim3x_avionics::command::{CheckCommand, Command};

use super::super::View;
use super::super::act::{Act, ListId, Popup};
use super::super::forms::{self, Tile};
use super::super::style::bold;

/// Height of a row, and how many lines of a note one takes. The lines of a longer note are as
/// far apart from row to row as within one.
const ROW: f32 = 46.0;
const LINES: usize = 3;
const PITCH: f32 = ROW / LINES as f32;
const NOTE: f32 = PageCaps::LABEL;

/// A row of the window.
enum Row<'a> {
    /// The item at the index, with its challenge and its response.
    Check(usize, [&'a str; 2]),
    /// Some lines of a note or a warning, and how far down the first is.
    Words(Vec<String>, Rgba8, f32),
}

fn send(command: CheckCommand) -> Act {
    Act::Send(Command::Check(command))
}

/// A checklist: pressing an item ticks it.
pub(super) fn draw(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, window: Rect, index: usize) {
    let lists = view.suite.checklists();
    let Some(list) = lists.get(index) else {
        let inside = ui.window(window, "Checklist", Some(Act::Nothing));
        forms::nothing(ui, inside, "No such checklist");
        return;
    };
    let inside = ui.window(window, &list.title, Some(Act::Nothing));
    let next = index.wrapping_add(1);
    let tiles = vec![
        Tile::new("Reset", send(CheckCommand::ResetList(index))),
        Tile::new("Next\nChecklist", Act::Instead(Popup::Checklist(next)))
            .enabled(next < lists.len()),
    ];
    let body = super::footer(ui, inside, tiles);
    let rows = rows(ui, list, body.w - 28.0);
    let place = (ListId::Popup, body, ROW);
    forms::list(
        ui,
        view.state,
        place,
        rows.len(),
        |ui, row, cell| match rows.get(row) {
            Some(Row::Check(item, words)) => {
                let cell = cell.inset(2.0);
                let ticked = view.suite.checks.is_ticked(index, *item);
                check(ui, cell, *words, ticked);
                ui.hit(cell, send(CheckCommand::Item(index, *item, !ticked)));
            }
            Some(Row::Words(lines, colour, down)) => {
                let (_, cell) = cell.split_top(*down);
                note(ui, cell, lines, *colour);
            }
            None => {}
        },
    );
}

/// The rows of `list`, with its notes no wider than `wide`.
fn rows<'a>(ui: &mut Ui<'_, '_, Act>, list: &'a Checklist, wide: f32) -> Vec<Row<'a>> {
    let mut rows = Vec::new();
    for (index, item) in list.items.iter().enumerate() {
        let (words, colour) = match item {
            CheckItem::Check {
                challenge,
                response,
            } => {
                rows.push(Row::Check(index, [challenge, response]));
                continue;
            }
            CheckItem::Note(words) => (words, Theme::LABEL),
            CheckItem::Warning(words) => (words, Theme::YELLOW),
        };
        let lines = forms::wrapped(ui, bold(NOTE, colour), wide, words);
        // A short one is in the middle of its row.
        let down = LINES.saturating_sub(lines.len()) as f32 * PITCH / 2.0;
        let some = lines.chunks(LINES);
        rows.extend(some.map(|lines| Row::Words(lines.to_vec(), colour, down)));
    }
    rows
}

/// Some lines of a note, from the top of `cell` down, beside a bar.
fn note(ui: &mut Ui<'_, '_, Act>, cell: Rect, lines: &[String], colour: Rgba8) {
    let mut y = cell.y + PITCH / 2.0;
    for line in lines {
        let bar = Rect::centred(pt(cell.x + 3.5, y), 3.0, PITCH);
        ui.canvas.fill(bar, colour);
        let place = pt(cell.x + 14.0, y);
        ui.canvas.text(place, bold(NOTE, colour).left(), line);
        y += PITCH;
    }
}

/// An item with its box, in which a check stands once it is `ticked`.
fn check(ui: &mut Ui<'_, '_, Act>, cell: Rect, [challenge, response]: [&str; 2], ticked: bool) {
    ui.button_body(cell, ButtonLook::default());
    let y = cell.centre().y;
    let square = Rect::centred(pt(cell.x + 22.0, y), 22.0, 22.0);
    ui.canvas.frame(square, 2.0, Theme::WHITE);
    if ticked {
        let tick = [
            pt(square.x + 4.0, square.y + 11.0),
            pt(square.x + 9.0, square.y + 17.0),
            pt(square.x + 18.0, square.y + 4.0),
        ];
        ui.canvas.path(&tick, 3.0, Theme::GREEN);
    }
    let colour = if ticked { Theme::GREEN } else { Theme::WHITE };
    ui.canvas.text_fitted(
        pt(cell.x + 44.0, y),
        bold(PageCaps::ROW, colour).left(),
        cell.w * 0.46,
        challenge,
    );
    ui.canvas.text_fitted(
        pt(cell.right() - 10.0, y),
        bold(PageCaps::ROW, colour).right(),
        cell.w * 0.42,
        response,
    );
}
