//! The windows a radio is tuned in and a code is set in.

use sim_glass::{ButtonLook, PageCaps, Rect, Ui};

use sim3x_avionics::Suite;
use sim3x_avionics::command::{Command, RadioCommand, TunerId};
use sim3x_avionics::suite::radios::{Band, TransponderMode, Tuner, UserFrequencyCommand, written};

use super::super::View;
use super::super::act::{Act, Entry, KeyCap, Pad, Popup, RadioWindow, TextFor};
use super::super::forms;
use super::super::level::{Level, squelch};
use super::caps::round_key;
use super::keys::{Sign, key};
use super::lies::{CODE, COM, Lies, NAV};
use super::meaning::khz;
use super::plate::Dialled;

/// Where the window of `entry` has its keys.
const fn lies(entry: &Entry) -> Lies {
    match entry {
        Entry::Code => CODE,
        Entry::Frequency(TunerId::Com(_)) => COM,
        _ => NAV,
    }
}

/// Whether `entry` has a window of its own here.
pub(super) const fn has_window(entry: &Entry) -> bool {
    matches!(entry, Entry::Code | Entry::Frequency(_))
}

/// Size of the window.
pub(super) const fn size(entry: &Entry) -> [f32; 2] {
    lies(entry).window
}

/// `COM 1`, `NAV 2`.
pub(crate) fn name(id: TunerId) -> String {
    match id {
        TunerId::Com(index) => format!("COM {}", index + 1),
        TunerId::Nav(index) => format!("NAV {}", index + 1),
    }
}

/// Whether something else than what is in use has been dialled or chosen.
fn changed(pad: &Pad, suite: &Suite) -> bool {
    pad.typed != super::prefill::present(&pad.entry, suite, pad.worked)
        || (pad.entry == Entry::Code && pad.mode != suite.radios.transponder.mode)
}

/// Draws the window of `pad`.
pub(super) fn draw(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, pad: &Pad, window: Rect) {
    match pad.entry {
        Entry::Frequency(id) => frequency(ui, view, pad, id, window),
        _ => transponder(ui, view, pad, window),
    }
}

fn figure(ui: &mut Ui<'_, '_, Act>, cell: Rect, figure: u8) {
    let letter = char::from(b'0' + figure);
    let act = Some(Act::Key(KeyCap::Type(letter)));
    round_key(ui, cell, &letter.to_string(), PageCaps::FIGURE, act);
}

fn backspace(ui: &mut Ui<'_, '_, Act>, lies: &Lies, window: Rect) {
    let act = Act::Key(KeyCap::Backspace);
    key(ui, lies.head(window, 1), Sign::Backspace, act);
}

fn frequency(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, pad: &Pad, id: TunerId, window: Rect) {
    ui.window(window, &name(id), Some(Act::Nothing));
    let Some(tuner) = view.suite.radios.tuner(id) else {
        return;
    };
    let lies = lies(&pad.entry);
    let station = khz(&pad.typed).and_then(|khz| view.cache.stations.get(&khz));
    let [left, right] = [lies.head(window, 0), lies.head(window, 1)];
    let dialled = Dialled {
        name: "Standby Frequency",
        unit: "",
        note: station.map_or("", String::as_str),
        wide: right.x - left.right() - 12.0,
        lit: tuner.squelch_open,
    };
    dialled.draw(ui, view.suite, pad, lies.dialled(window));
    backspace(ui, &lies, window);
    let look_up = Act::Open(Popup::Radio(RadioWindow::Find(id)));
    key(ui, left, Sign::Find, look_up);
    for index in 0..9_u8 {
        let aside = f32::from(index % 3) - 1.0;
        figure(ui, lies.round(window, aside, index / 3), index + 1);
    }
    figure(ui, lies.round(window, 0.0, 3), 0);
    if let TunerId::Com(index) = id {
        com_controls(ui, view.suite, (index, tuner), &lies, window);
    }
    frequency_foot(ui, view, pad, (id, &lies), window);
}

/// The squelch and the volume, beside the lowest key.
fn com_controls(
    ui: &mut Ui<'_, '_, Act>,
    suite: &Suite,
    (index, tuner): (u8, &Tuner),
    lies: &Lies,
    window: Rect,
) {
    let look = ButtonLook::default().sized(PageCaps::ROW);
    let act = Act::Send(squelch(index, tuner));
    let left = lies.side(window, false, 0);
    ui.toggle(left, "Squelch", tuner.squelch_open, look, act);
    let level = Level::Com(index);
    let open = Act::Open(Popup::Radio(RadioWindow::Volume(level)));
    let right = lies.side(window, true, 0);
    ui.setting(right, "Volume", &level.percent(suite), look, open);
}

/// The button that leaves: `Back` while nothing has changed.
fn leave(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, pad: &Pad, cell: Rect) {
    let sign = if changed(pad, view.suite) {
        Sign::Cancel
    } else {
        Sign::Back
    };
    key(ui, cell, sign, Act::Close);
}

fn frequency_foot(
    ui: &mut Ui<'_, '_, Act>,
    view: &View<'_>,
    pad: &Pad,
    (id, lies): (TunerId, &Lies),
    window: Rect,
) {
    let look = ButtonLook::default().sized(PageCaps::ROW);
    leave(ui, view, pad, lies.foot(window, 0));
    // A navigation receiver has nothing to monitor.
    let mut next = 1;
    if let (TunerId::Com(_), Some(tuner)) = (id, view.suite.radios.tuner(id)) {
        let listen = RadioCommand::Monitor(id, !tuner.monitoring);
        let act = Act::Send(Command::Radio(listen));
        let place = lies.foot(window, next);
        ui.toggle(place, "Monitor", tuner.monitoring, look, act);
        next = 2;
    }
    let transfer = Act::Key(KeyCap::Transfer);
    key(ui, lies.foot(window, next), Sign::Transfer, transfer);
    let enter = Act::Key(KeyCap::Enter);
    key(ui, lies.last(window), Sign::Enter, enter);
}

fn transponder(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, pad: &Pad, window: Rect) {
    let lies = &CODE;
    ui.window(window, "Transponder", Some(Act::Nothing));
    let dialled = Dialled {
        name: "",
        unit: "",
        note: "",
        wide: 0.0,
        lit: false,
    };
    dialled.draw(ui, view.suite, pad, lies.dialled(window));
    backspace(ui, lies, window);
    let look = ButtonLook::default().sized(PageCaps::ROW);
    let act = Act::SendClose(Command::Radio(RadioCommand::VisualCode));
    ui.button(lies.head(window, 0), "VFR", look, act);
    for index in 0..8_u8 {
        let aside = f32::from(index % 4) - 1.5;
        figure(ui, lies.round(window, aside, index / 4), index);
    }
    modes(ui, view.suite, pad.mode, window);
    identity(ui, view.suite, window.part([21.0, 472.0], [390.0, 56.0]));

    let radio = &view.suite.radios.transponder;
    leave(ui, view, pad, lies.foot(window, 0));
    let able = look.enabled(pad.mode != TransponderMode::Standby);
    let middle = lies.foot(window, 1);
    if changed(pad, view.suite) {
        ui.button(middle, "ENT+ID", able, Act::Key(KeyCap::EnterIdent));
    } else {
        let ident = Act::Send(Command::Radio(RadioCommand::Ident));
        ui.toggle(middle, "IDENT", radio.ident_s > 0.0, able, ident);
    }
    let enter = Act::Key(KeyCap::Enter);
    key(ui, lies.last(window), Sign::Enter, enter);
}

/// The name of the flight, and whether the aircraft says where it is.
fn identity(ui: &mut Ui<'_, '_, Act>, suite: &Suite, row: Rect) {
    let radio = &suite.radios.transponder;
    let look = ButtonLook::default().sized(PageCaps::LABEL);
    let enter = Act::Enter(Entry::Text(TextFor::FlightId));
    let half = |column| row.cell([2, 1], [column, 0], 8.0);
    ui.setting(half(0), "Flight ID", &radio.flight_id, look, enter);
    let sent = if radio.broadcasts {
        "Enabled"
    } else {
        "Disabled"
    };
    let turn = RadioCommand::Broadcast(!radio.broadcasts);
    let act = Act::Send(Command::Radio(turn));
    ui.setting(half(1), "ADS-B Transmit", sent, look, act);
}

/// The modes on one button in their frame, the one that is `chosen` lit.
fn modes(ui: &mut Ui<'_, '_, Act>, suite: &Suite, chosen: TransponderMode, window: Rect) {
    let automatic = if suite.sensed.on_ground { "GND" } else { "ALT" };
    let modes = [
        ("STBY", TransponderMode::Standby),
        ("ON", TransponderMode::On),
        (automatic, TransponderMode::Altitude),
    ];
    let frame = window.part([17.0, 336.0], [397.0, 128.0]);
    forms::framed(ui, frame, "Mode");
    let body = window.part([37.5, 365.0], [357.0, 80.0]);
    let parts = modes.map(|(name, mode)| (name, chosen == mode, Act::Key(KeyCap::Mode(mode))));
    forms::parts(ui, body, &parts);
}

impl Pad {
    /// Tunes a frequency with a knob: the outer ring turns the megahertz, the inner one
    /// the channel. `false` when something else is being dialled.
    pub(super) fn tune(&mut self, inner: bool, clicks: i32) -> bool {
        let band = match self.entry {
            Entry::Frequency(TunerId::Com(_)) => Band::Com,
            Entry::Frequency(TunerId::Nav(_)) => Band::Nav,
            _ => return false,
        };
        let dialled = khz(&self.typed).filter(|khz| band.tunes(*khz));
        let from = dialled.unwrap_or(match band {
            Band::Com => 118_000,
            Band::Nav => 108_000,
        });
        let khz = if inner {
            band.turned_channel(from, clicks)
        } else {
            band.turned_mhz(from, clicks)
        };
        self.typed = written(khz, band).replace('.', "");
        self.fresh = true;
        true
    }
}

/// Puts what was dialled into use at once, if the radio takes it.
pub(super) fn transfer(act: Act) -> Act {
    match act {
        Act::SendClose(Command::Radio(RadioCommand::Standby(id, khz))) => {
            Act::SendClose(Command::Radio(RadioCommand::Active(id, khz)))
        }
        other => other,
    }
}

/// What entering the code and the mode does, `identified` with the pulse after them.
pub(super) fn answering(pad: &Pad, identified: bool) -> Result<Act, &'static str> {
    const FOUR: &str = "Enter four digits 0 to 7";
    if pad.typed.len() != 4 {
        return Err(FOUR);
    }
    let code = u16::from_str_radix(&pad.typed, 8).map_err(|_| FOUR)?;
    let mut acts = vec![
        RadioCommand::Transponder(pad.mode),
        RadioCommand::Code(code),
    ];
    acts.extend(identified.then_some(RadioCommand::Ident));
    let sent = |command| Act::Send(Command::Radio(command));
    let sent = acts.into_iter().map(sent);
    Ok(Act::All(sent.chain([Act::Close]).collect()))
}

/// What entering the frequency of one of the crew's own does.
pub(super) fn own(index: usize, band: Band, typed: &str) -> Result<Act, &'static str> {
    let khz = khz(typed)
        .filter(|khz| band.tunes(*khz))
        .ok_or("Invalid frequency")?;
    let tune = UserFrequencyCommand::Tune(index, khz);
    Ok(Act::SendClose(Command::Radio(RadioCommand::User(tune))))
}
