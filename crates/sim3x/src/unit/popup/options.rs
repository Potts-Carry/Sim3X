//! The options of the flight instruments, the timer, the messages and the choice of a
//! data field.

use sim_glass::{ButtonLook, PageCaps, Rect, Theme, Ui, pt};

use sim3x_avionics::command::{Command, NavCommand, Setting};
use sim3x_avionics::suite::alerts::MinimumsStage;
use sim3x_avionics::suite::nav::BearingSource;
use sim3x_avionics::suite::settings::{DataField, Inset, PfdSetup};
use sim3x_avionics::suite::timers::TimerCommand;

use super::super::View;
use super::super::act::{Act, Choices, Entry, FieldPlace, ListId, Popup, Setup};
use super::super::fields;
use super::super::forms::{self, Row};
use super::super::style::{bold, duration};

/// A choice among the values of a setting of the flight display.
pub(super) fn pfd_choice<T: Copy + PartialEq>(
    setup: PfdSetup,
    name: &str,
    now: T,
    values: &[(&str, T)],
    put: impl Fn(&mut PfdSetup, T),
) -> Row {
    let chosen = values.iter().position(|(_, value)| *value == now);
    let options = values
        .iter()
        .map(|(label, value)| {
            let mut changed = setup;
            put(&mut changed, *value);
            let act = Act::SendClose(Command::Set(Setting::Pfd(changed)));
            ((*label).to_owned(), act)
        })
        .collect();
    Row::choice(name, chosen.unwrap_or(0), options)
}

const INSETS: [(&str, Inset); 6] = [
    ("Off", Inset::Off),
    ("Map", Inset::Map),
    ("Traffic", Inset::Traffic),
    ("Flight Plan", Inset::FlightPlan),
    ("Nearest Airports", Inset::NearestAirports),
    ("G Meter", Inset::GMeter),
];

fn bearing(name: &str, index: u8, now: BearingSource) -> Row {
    let sources = [
        ("Off", BearingSource::Off),
        ("GPS", BearingSource::Gps),
        ("VLOC 1", BearingSource::Vloc(0)),
        ("VLOC 2", BearingSource::Vloc(1)),
        ("Best Airport", BearingSource::BestAirport),
        ("Nearest Airport", BearingSource::NearestAirport),
    ];
    let chosen = sources.iter().position(|(_, source)| *source == now);
    let options = sources
        .iter()
        .map(|(label, source)| {
            let command = Command::Nav(NavCommand::Bearing(index, *source));
            ((*label).to_owned(), Act::SendClose(command))
        })
        .collect();
    Row::choice(name, chosen.unwrap_or(0), options)
}

/// The options of the flight instruments.
pub(super) fn pfd(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, window: Rect) {
    let inside = ui.window(window, "PFD Options", Some(Act::Nothing));
    let suite = view.suite;
    let setup = suite.settings.pfd;
    let [left, right] = setup.insets;
    let [first, second] = suite.nav.bearing_sources;
    let minimums = suite
        .selections
        .minimums_ft
        .map_or_else(|| "Set...".to_owned(), |ft| format!("{ft:.0} FT"));
    let running = suite.timers.user.running;
    let toggle = if running {
        TimerCommand::Stop
    } else {
        TimerCommand::Start
    };
    let timer = format!(
        "{} {}",
        if running { "Stop" } else { "Start" },
        duration(suite.timers.user.elapsed_s)
    );
    let rows = [
        pfd_choice(setup, "Left Inset Window", left, &INSETS, |s, inset| {
            s.insets = [inset, s.insets[1]];
        }),
        pfd_choice(setup, "Right Inset Window", right, &INSETS, |s, inset| {
            s.insets = [s.insets[0], inset];
        }),
        super::navigator::needle_source(suite),
        bearing("Bearing Pointer 1", 0, first),
        bearing("Bearing Pointer 2", 1, second),
        Row::Value("Timer".to_owned(), timer, Act::Send(Command::Timer(toggle))),
        Row::Value(
            "Reset Timer".to_owned(),
            "Reset".to_owned(),
            Act::Send(Command::Timer(TimerCommand::Reset)),
        ),
        Row::Tinted(
            "Minimums".to_owned(),
            minimums,
            if suite.alerts.minimums == MinimumsStage::Reached {
                Theme::YELLOW
            } else {
                Theme::CYAN
            },
            Act::Enter(Entry::Minimums),
        ),
        Row::Button(
            "More Options...".to_owned(),
            Act::Instead(Popup::Setup(Setup::Pfd)),
        ),
    ];
    forms::form(ui, view.state, ListId::Popup, inside, &rows);
}

/// The timer.
pub(super) fn timer(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, window: Rect) {
    let inside = ui.window(window, "Timer", Some(Act::Nothing));
    let timer = view.suite.timers.user;
    let (name, command) = if timer.running {
        ("Stop", TimerCommand::Stop)
    } else {
        ("Start", TimerCommand::Start)
    };
    let (run, reset) = inside.inset(5.0).split_left(inside.w * 0.62);
    let time = duration(timer.elapsed_s);
    let look = ButtonLook::default().sized(PageCaps::VALUE);
    let act = Act::Send(Command::Timer(command));
    ui.setting(run.inset(3.0), name, &time, look, act);
    let act = Act::Send(Command::Timer(TimerCommand::Reset));
    ui.button(reset.inset(3.0), "Reset", look, act);
}

/// The data fields that can stand where was pressed, with their present values.
pub(super) fn fields(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, window: Rect, place: FieldPlace) {
    let inside = ui.window(window, "Select Data Field", Some(Act::Nothing));
    let offered: Vec<DataField> = match place {
        FieldPlace::Bar(_) => DataField::of_the_bar().collect(),
        FieldPlace::Page(_) => DataField::of_the_page().collect(),
    };
    let place = (ListId::Popup, inside, 44.0);
    forms::list(ui, view.state, place, offered.len(), |ui, index, cell| {
        let Some(field) = offered.get(index) else {
            return;
        };
        let cell = cell.inset(2.0);
        ui.button_body(cell, sim_glass::ButtonLook::default());
        let shown = fields::value(view.suite, *field);
        let y = cell.centre().y;
        ui.canvas.text(
            pt(cell.x + 10.0, y),
            bold(PageCaps::ROW, Theme::CYAN).left(),
            field.label(),
        );
        ui.canvas.text_fitted(
            pt(cell.x + 126.0, y),
            bold(PageCaps::ROW, Theme::WHITE).left(),
            cell.w - 256.0,
            field.title(),
        );
        let value = bold(PageCaps::ROW, Theme::MAGENTA);
        let right = pt(cell.right() - 10.0, y);
        forms::measured(ui, right, value, (&shown.text, shown.unit));
        ui.hit(cell, Act::Field(*field));
    });
}

/// A list of names, each doing something.
pub(crate) fn chooser(title: &str, options: Vec<(String, Act)>) -> Act {
    Act::Open(Popup::Choices(Box::new(Choices {
        title: title.to_owned(),
        options,
        chosen: None,
    })))
}
