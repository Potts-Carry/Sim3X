//! The databases on the memory card, and installing them.

use sim_glass::{ButtonLook, PageCaps, Rect, Rgba8, Theme, Ui, pt};

use sim3x_avionics::command::Command;
use sim3x_avionics::suite::updates::{
    DatabaseCommand, DatabaseSlot, Issue, Offered, Standing, UpdateOutcome, Updates,
};

use super::super::super::View;
use super::super::super::act::{Act, ListId, Popup};
use super::super::super::forms;
use super::super::super::style::bold;

/// Heights of the title, of a row with the gap to the next, and of the bar at the foot.
const TITLE: f32 = 42.0;
const ROW: f32 = 73.0;
const GAP: f32 = 7.0;
const FOOT: f32 = 63.0;
const BAR: Rgba8 = Rgba8::rgb(52, 61, 73);

fn send(command: DatabaseCommand) -> Act {
    Act::Send(Command::Databases(command))
}

/// Draws the page in all of `page`: a row for each database on the card, and what the crew
/// can do next.
pub(crate) fn draw(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, page: Rect) {
    let updates = &view.suite.updates;
    ui.canvas.fill(page, Theme::WINDOW);
    let (title, body) = page.split_top(TITLE);
    let style = bold(PageCaps::TITLE, Theme::WHITE);
    ui.canvas
        .text_fitted(title.centre(), style, title.w - 16.0, "Update Databases");
    let under = [title.x, title.right()].map(|x| pt(x, title.bottom() - 1.0));
    ui.canvas.path(&under, 2.0, Theme::EDGE);
    let (rows, strip) = body.split_bottom(FOOT);
    let rows = Rect::new(rows.x + GAP, rows.y, rows.w - 2.0 * GAP, rows.h);
    let offered = updates.offered();
    if offered.is_empty() {
        forms::nothing(ui, rows, absent(&updates.slot));
    }
    let place = (ListId::Popup, rows, ROW);
    forms::list(ui, view.state, place, offered.len(), |ui, index, cell| {
        if let Some(offered) = offered.get(index) {
            let frame = Rect::new(cell.x, cell.y + GAP / 2.0, cell.w, cell.h - GAP);
            row(ui, updates, offered, frame);
        }
    });
    foot(ui, updates, strip);
}

/// Why there are no databases to show.
const fn absent(slot: &DatabaseSlot) -> &'static str {
    match slot {
        DatabaseSlot::Unknown | DatabaseSlot::Empty => "No Memory Card",
        DatabaseSlot::Fixed => "Databases cannot be updated here",
        DatabaseSlot::Card(_) => "No Databases on the Card",
    }
}

/// What tells one issue of a database from another: its cycle, else its day.
fn version(issue: &Issue) -> &str {
    let edition = &issue.edition;
    if edition.cycle.is_empty() {
        &edition.effective
    } else {
        &edition.cycle
    }
}

/// A database: the one on the card, the one installed beneath it, and a green check when that
/// needs no update.
fn row(ui: &mut Ui<'_, '_, Act>, updates: &Updates, offered: &Offered, cell: Rect) {
    let standing = updates.standing(&offered.file);
    if ui.is_pressed(cell) {
        ui.canvas.fill(cell, Theme::RULE);
    }
    ui.canvas.frame(cell, 1.0, Theme::RULE);
    if offered.is_current() || standing == Standing::Ended(UpdateOutcome::Installed) {
        let (x, y) = (cell.x + 10.0, cell.centre().y);
        let check = [pt(x, y), pt(x + 5.0, y + 5.0), pt(x + 14.0, y - 6.0)];
        ui.canvas.path(&check, 3.0, Theme::GREEN);
    }
    let on_card = offered.on_card.as_ref().map_or("", version);
    let name = format!("{} {on_card}", offered.coverage);
    let (beneath, sound) = beneath(offered, standing);
    let colour = if sound { Theme::WHITE } else { Theme::YELLOW };
    let left = cell.x + 34.0;
    let wide = cell.right() - left - 8.0;
    for (y, style, words) in [
        (
            cell.y + 22.0,
            bold(PageCaps::ROW, Theme::WHITE),
            name.trim_end(),
        ),
        (cell.y + 44.0, bold(PageCaps::SMALL, colour), &beneath),
    ] {
        ui.canvas
            .text_fitted(pt(left, y), style.left(), wide, words);
    }
    let idle = !matches!(standing, Standing::Waiting | Standing::Copying(_));
    if idle && updates.is_whole(offered) {
        let update = send(DatabaseCommand::Update(offered.file.clone()));
        let question = Popup::asking("Update selected database?", update);
        ui.hit(cell, Act::Open(question));
    }
}

/// The second line of a row, and whether all is well.
fn beneath(offered: &Offered, standing: Standing) -> (String, bool) {
    let aboard = match &offered.aboard {
        Some(aboard) => format!("Installed {}", version(aboard)),
        None => "Not installed".to_owned(),
    };
    let aboard = aboard.trim_end().to_owned();
    match standing {
        Standing::Waiting => ("Waiting".to_owned(), true),
        Standing::Copying(percent) => (format!("Updating {percent}%"), true),
        Standing::Ended(UpdateOutcome::Installed) => {
            (UpdateOutcome::Installed.message().to_owned(), true)
        }
        Standing::Ended(failed) => (format!("{aboard}. {}", failed.message()), false),
        Standing::Offered if offered.on_card.is_none() => {
            (format!("{aboard}. The file on the card is damaged"), false)
        }
        Standing::Offered => (aboard, true),
    }
}

/// Updates everything, or says how to go on.
fn foot(ui: &mut Ui<'_, '_, Act>, updates: &Updates, strip: Rect) {
    ui.canvas.fill(strip, BAR);
    let busy = updates.left() > 0;
    let words = if busy {
        "Updating databases. Do not remove the card."
    } else if updates.has_installed() {
        "Press the BACK key to finish and reboot"
    } else {
        "Press the BACK key to finish"
    };
    let middle = strip.centre();
    let button = Rect::centred(middle, 180.0, 44.0);
    let look = ButtonLook::default();
    let style = bold(PageCaps::ROW, Theme::WHITE);
    match (updates.has_newer() && !busy, updates.has_installed()) {
        (true, false) => ui.button(button, "Update All", look, send(DatabaseCommand::UpdateAll)),
        // Not everything went in, so there is a way to try again and a way to go on.
        (true, true) => {
            let (words_at, rest) = strip.split_left(strip.w - 190.0);
            let button = Rect::centred(rest.centre(), 180.0, 44.0);
            ui.button(button, "Update All", look, send(DatabaseCommand::UpdateAll));
            ui.canvas
                .text_fitted(words_at.centre(), style, words_at.w - 8.0, words);
        }
        (false, _) => ui.canvas.text_fitted(middle, style, strip.w - 8.0, words),
    }
}
