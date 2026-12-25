//! The checklists.

use sim_glass::{ButtonLook, PageCaps, Rect, Theme, Ui, pt};

use sim3x_avionics::checklists::{CheckItem, Checklist};
use sim3x_avionics::command::{CheckCommand, Command};

use super::super::View;
use super::super::act::{Act, ListId, Popup};
use super::super::forms::{self, Row};
use super::super::style::bold;

/// The page.
pub(super) fn draw(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, area: Rect) {
    let area = refused(ui, view, area.inset(6.0));
    let lists = view.suite.checklists();
    if lists.is_empty() {
        forms::nothing(ui, area, "No Checklists");
        return;
    }
    let place = (ListId::Page, area, 50.0);
    forms::list(ui, view.state, place, lists.len(), |ui, index, cell| {
        if let Some(list) = lists.get(index) {
            row(ui, list, view.suite.checks.done(index), cell.inset(2.0));
            ui.hit(cell.inset(2.0), Act::Open(Popup::Checklist(index)));
        }
    });
}

/// Says above the lists why those of the card are not among them. Returns the rest of `area`.
fn refused(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, area: Rect) -> Rect {
    let Some(fault) = view.suite.checks.fault() else {
        return area;
    };
    let (told, rest) = area.split_top(26.0);
    let style = bold(PageCaps::LABEL, Theme::YELLOW);
    ui.canvas
        .text_fitted(told.centre(), style, told.w - 8.0, &fault.message());
    rest
}

/// A list, and how many of its items are `done`.
fn row(ui: &mut Ui<'_, '_, Act>, list: &Checklist, done: usize, cell: Rect) {
    ui.button_body(cell, ButtonLook::default());
    let checks = list.items.iter();
    let checks = checks.filter(|item| matches!(item, CheckItem::Check { .. }));
    let checks = checks.count();
    let emergency = list.group.eq_ignore_ascii_case("Emergency");
    let colour = if emergency {
        Theme::YELLOW
    } else {
        Theme::WHITE
    };
    let y = cell.centre().y;
    ui.canvas.text_fitted(
        pt(cell.x + 12.0, y),
        bold(PageCaps::ROW, colour).left(),
        cell.w - 190.0,
        &list.title,
    );
    ui.canvas.text(
        pt(cell.right() - 66.0, y),
        bold(PageCaps::LABEL, Theme::LABEL).right(),
        &list.group,
    );
    let whole = done == checks;
    let colour = if whole { Theme::GREEN } else { Theme::CYAN };
    ui.canvas.text(
        pt(cell.right() - 12.0, y),
        bold(PageCaps::LABEL, colour).right(),
        &format!("{done}/{checks}"),
    );
}

/// The page's menu.
pub(super) fn menu() -> Vec<Row> {
    let reset = Command::Check(CheckCommand::ResetAll);
    vec![Row::Button(
        "Reset All Checklists".to_owned(),
        Act::SendClose(reset),
    )]
}
