//! The setup of the radio link to the crew's own devices.

use std::f32::consts::FRAC_PI_4;

use sim_glass::{ButtonLook, Canvas, PageCaps, Point, Rect, Rgba8, Theme, Ui, pt};

use sim3x_avionics::command::{Command, RadioCommand};
use sim3x_avionics::suite::radios::{DeviceLink, LinkCommand, LinkStage, PairedDevice, Wireless};

use super::super::super::View;
use super::super::super::act::{Act, Choices, Entry, ListId, Popup, Setup, TextFor};
use super::super::super::forms::{self, GAP, Tile};
use super::super::super::style::bold;

/// The colour of the waves.
const BLUE: Rgba8 = Rgba8::rgb(58, 146, 220);
/// Height of a device.
const DEVICE: f32 = 84.0;
/// Width of the button of a device.
const BUTTON: f32 = 180.0;

fn send(command: LinkCommand) -> Act {
    Act::Send(Command::Radio(RadioCommand::Link(command)))
}

/// Draws the page, and the question whether both devices show the same key over it.
pub(super) fn draw(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, window: Rect) {
    let link = &view.suite.radios.wireless;
    let inside = ui.window(window, "Bluetooth Setup", Some(Act::Nothing));
    let (top, rest) = inside.split_top(76.0);
    switches(ui, link, top);
    ui.canvas.line(
        pt(rest.x, rest.y),
        pt(rest.right(), rest.y),
        1.0,
        Theme::RULE,
    );
    let (heading, area) = rest.split_top(48.0);
    let low = heading.bottom() - 12.0;
    let style = bold(PageCaps::ROW, Theme::WHITE);
    ui.canvas
        .text(pt(heading.x + 8.0, low), style.left(), "Devices");
    let middle = pt(heading.right() - BUTTON - 56.0, heading.centre().y);
    for (line, name) in [-8.0, 8.0].into_iter().zip(["Automatic", "Reconnect"]) {
        ui.canvas.text(pt(middle.x, middle.y + line), style, name);
    }
    let searching = matches!(link.stage, LinkStage::Searching { .. });
    let spread = if searching {
        (view.now_s * 2.0).rem_euclid(4.0) as usize
    } else {
        0
    };
    if link.on {
        waves(ui.canvas, pt(heading.right() - 30.0, middle.y), spread);
    }
    devices(ui, view, (area, middle.x), searching);
    if let LinkStage::Asking { passkey, .. } = link.stage {
        ask(ui, window, passkey);
    }
}

/// The search, and the switch of the whole link.
fn switches(ui: &mut Ui<'_, '_, Act>, link: &Wireless, area: Rect) {
    let style = bold(PageCaps::ROW, Theme::WHITE);
    let at = pt(area.x + 8.0, area.centre().y);
    ui.canvas.text(at, style.left(), "Bluetooth");
    let right = area.split_left(area.w * 0.34).1.inset(6.0);
    let cell = |place| right.cell([3, 1], [place, 0], GAP);
    let search = Tile::new("Search", send(LinkCommand::Search)).enabled(link.on);
    search.draw(ui, cell(0));
    for (place, (name, on)) in [(1, ("Off", false)), (2, ("On", true))] {
        let tile = Tile::new(name, send(LinkCommand::Switch(on))).lamp(link.on == on);
        tile.draw(ui, cell(place));
    }
}

/// The paired devices, and those the search has found.
fn devices(
    ui: &mut Ui<'_, '_, Act>,
    view: &View<'_>,
    (area, tick_x): (Rect, f32),
    searching: bool,
) {
    let link = &view.suite.radios.wireless;
    let count = link.paired.len().saturating_add(link.found.len());
    if count == 0 {
        let words = match (link.on, searching) {
            (false, _) => "Bluetooth is off",
            (true, true) => "Searching...",
            (true, false) => "No Devices Found",
        };
        forms::nothing(ui, area, words);
        return;
    }
    let place = (ListId::Popup, area, DEVICE);
    forms::list(ui, view.state, place, count, |ui, index, cell| {
        let cell = cell.inset(3.0);
        ui.canvas.frame(cell, 1.0, Theme::RULE);
        let button = cell.split_left(cell.w - BUTTON).1.inset(8.0);
        let (name, colour, says, act) = if let Some(known) = link.paired.get(index) {
            if known.reconnects {
                tick(ui.canvas, pt(tick_x, cell.centre().y));
            }
            let (says, act) = turned_over(known);
            (known.name.as_str(), Theme::CYAN, says, act)
        } else {
            let index = index.saturating_sub(link.paired.len());
            let Some(name) = link.found.get(index) else {
                return;
            };
            let act = send(LinkCommand::Pair(name.clone()));
            (name.as_str(), Theme::WHITE, "Not Paired", act)
        };
        let room = tick_x - 40.0 - cell.x;
        let at = pt(cell.x + 10.0, cell.centre().y);
        ui.canvas
            .text_fitted(at, bold(PageCaps::ROW, colour).left(), room, name);
        ui.button(
            button,
            says,
            ButtonLook::default().sized(PageCaps::ROW),
            act,
        );
    });
}

/// What the button of a paired device says, and does.
fn turned_over(known: &PairedDevice) -> (&'static str, Act) {
    let name = known.name.clone();
    match known.link {
        DeviceLink::Connected => ("Connected", send(LinkCommand::Disconnect(name))),
        DeviceLink::Apart | DeviceLink::Released => {
            ("Not Connected", send(LinkCommand::Connect(name)))
        }
    }
}

/// Asks whether the other device shows the same key.
fn ask(ui: &mut Ui<'_, '_, Act>, window: Rect, passkey: u32) {
    ui.hit(window, Act::Nothing);
    let small = Rect::centred(window.centre(), 380.0, 270.0);
    let inside = ui.window(small, "Bluetooth", Some(Act::Nothing));
    let (words, buttons) = inside.split_bottom(62.0);
    let key = format!("Bluetooth passkey is {passkey:06}");
    let at = pt(words.centre().x, words.y + 28.0);
    ui.canvas.text(at, bold(PageCaps::ROW, Theme::WHITE), &key);
    let answers = [("Reject", false), ("OK", true)];
    let tiles = answers.map(|(name, same)| Tile::new(name, send(LinkCommand::Confirm(same))));
    forms::grid(ui, buttons, 2, 56.0, tiles.to_vec());
}

/// The waves of the link, the outer ones only while `spread` says so.
fn waves(c: &mut Canvas<'_>, at: Point, spread: usize) {
    for ring in 0..3 {
        let colour = if ring < spread || spread == 0 {
            BLUE
        } else {
            Theme::RULE
        };
        let radius = 7.0 + 6.0 * ring as f32;
        // Open to the right, as in the figure.
        c.arc(at, radius, [5.0 * FRAC_PI_4, 2.0 * FRAC_PI_4], 3.0, colour);
    }
}

fn tick(c: &mut Canvas<'_>, at: Point) {
    let way = [
        pt(at.x - 8.0, at.y),
        pt(at.x - 2.0, at.y + 7.0),
        pt(at.x + 9.0, at.y - 8.0),
    ];
    c.path(&way, 3.0, Theme::GREEN);
}

/// The menu of the page.
pub(crate) fn menu() -> Popup {
    let paired = Act::Instead(Popup::Setup(Setup::PairedDevices));
    let forget = Popup::asking("Forget all devices?", send(LinkCommand::ForgetAll));
    let restore = "Switch Bluetooth off and forget all devices?";
    let restore = Popup::asking(restore, send(LinkCommand::RestoreDefault));
    let options = [
        ("Manage Paired Devices", paired),
        ("Forget All Devices", Act::Instead(forget)),
        (
            "Edit GDU Name",
            Act::Enter(Entry::Text(TextFor::DisplayName)),
        ),
        ("Restore Default", Act::Instead(restore)),
    ];
    Popup::Choices(Box::new(Choices {
        title: "Bluetooth Menu".to_owned(),
        options: options.map(|(name, act)| (name.to_owned(), act)).to_vec(),
        chosen: None,
    }))
}

/// Draws the paired devices, each with what can be changed of it.
pub(super) fn paired(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, window: Rect) {
    let paired = &view.suite.radios.wireless.paired;
    let inside = ui.window(window, "Manage Paired Devices", Some(Act::Nothing));
    if paired.is_empty() {
        forms::nothing(ui, inside, "No Paired Devices");
        return;
    }
    let place = (ListId::Popup, inside, DEVICE);
    forms::list(ui, view.state, place, paired.len(), |ui, index, cell| {
        let Some(known) = paired.get(index) else {
            return;
        };
        let cell = cell.inset(3.0);
        ui.canvas.frame(cell, 1.0, Theme::RULE);
        let (left, right) = cell.split_left(cell.w - 280.0);
        let at = pt(left.x + 10.0, left.centre().y);
        let style = bold(PageCaps::ROW, Theme::CYAN).left();
        ui.canvas.text_fitted(at, style, left.w - 16.0, &known.name);
        let name = || known.name.clone();
        let reconnect = send(LinkCommand::Reconnect(name(), !known.reconnects));
        let question = format!("Forget {}?", known.name);
        let forget = Popup::asking(question, send(LinkCommand::Forget(name())));
        let tiles = vec![
            Tile::new("Automatic\nReconnect", reconnect).lamp(known.reconnects),
            Tile::new("Forget", Act::Open(forget)),
        ];
        let right = right.inset(6.0);
        forms::grid(ui, right, 2, right.h, tiles);
    });
}
