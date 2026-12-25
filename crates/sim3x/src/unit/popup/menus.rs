//! The menus.

use sim_glass::{ButtonLook, Rect, Theme, Ui, pt};

use sim3x_avionics::command::TunerId;
use sim3x_avionics::suite::fms::FlightPlan;

use super::super::View;
use super::super::act::{Act, Entry, HazardWindow, ListId, Page, PlanWindow, Popup, Setup, Tool};
use super::super::forms::{self, GAP, Row, Tile};
use super::super::page;
use super::super::planning::Worked;
use super::super::state::{main_pages, nearest_pages, page_names};
use super::super::style::bold;
use super::super::symbols;

/// The airport whose procedures are offered first: that of the approach in the plan being
/// worked on, else its destination, else the nearest.
pub(crate) fn procedures_airport(view: &View<'_>) -> Option<String> {
    let plan = view.state.worked_on().plan(view.suite);
    let loaded = plan.and_then(FlightPlan::approach);
    let loaded = loaded.map(|loaded| loaded.airport.clone());
    let airport = plan
        .and_then(FlightPlan::destination)
        .or(view.suite.nearest_airport.as_ref())
        .map(|point| point.ident.clone());
    loaded.or(airport)
}

/// The main menu.
pub(super) fn main(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, window: Rect) {
    let inside = ui.window(window, "Main Menu", Some(Act::Nothing));
    let open = |label: &str, popup: Popup| Tile::new(label, Act::Instead(popup));
    let tune = |label: &str, id| Tile::new(label, Act::Enter(Entry::Frequency(id)));
    let mut tiles = vec![
        tune("COM 1\nRadio", TunerId::Com(0)),
        tune("COM 2\nRadio", TunerId::Com(1)),
        tune("NAV 1\nRadio", TunerId::Nav(0)),
        tune("NAV 2\nRadio", TunerId::Nav(1)),
        open("Audio\nPanel", Popup::Audio),
        Tile::new("XPDR", Act::Enter(Entry::Code)),
        open("Flight\nControls", Popup::ModeController),
        open("PFD", Popup::PfdOptions),
        Tile::new("Direct-To", Act::DirectTo),
        open("GPS\nNavigator", Popup::Plan(PlanWindow::Navigator)),
        open("VNAV", Popup::Vnav),
        open("Flight Plan\nList", Popup::Tool(Tool::StoredPlans)),
        open("User\nWaypoints", Popup::Tool(Tool::UserPoints)),
        open("User\nTimer", Popup::Timer),
        // With the instruments on the whole screen there is no page to put them on.
        open("Track\nLog", Popup::Tool(Tool::TrackLog)).enabled(view.state.split),
        open("Flight\nLog", Popup::Tool(Tool::FlightLog)).enabled(view.state.split),
        open("Weight &\nBalance", Popup::Tool(Tool::WeightBalance)),
    ];
    // A list that is not there is not offered.
    if !view.suite.checklists().is_empty() {
        tiles.push(Tile::new("Checklists", Act::Show(Page::Checklists)));
    }
    tiles.extend([
        open("Data\nLink", Popup::Hazard(HazardWindow::DataLink)),
        open("Emergency", Popup::Emergency),
        Tile::new("Tools", Act::Open(Popup::Tool(Tool::More))),
        Tile::new("Setup", Act::Open(Popup::SetupMenu)),
    ]);
    forms::grid(ui, inside, 4, 92.0, tiles);
}

/// Tells that the same key leads on to the main menu.
fn to_main_menu(ui: &mut Ui<'_, '_, Act>, foot: Rect) {
    let middle = foot.centre();
    let key = Rect::centred(pt(middle.x - 56.0, middle.y), 54.0, 20.0);
    let grey = Theme::LABEL;
    ui.canvas.rounded(key, 5.0, None, Some((1.5, grey)));
    ui.canvas.text(key.centre(), bold(10.5, grey), "MENU");
    let words = bold(12.0, Theme::WHITE).left();
    ui.canvas
        .text(pt(key.right() + 8.0, middle.y), words, "for Main Menu");
}

/// The page's own menu.
pub(super) fn page(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, window: Rect) {
    let [name, _] = page_names(view.state.page);
    let inside = ui.window(window, &format!("{name} Options"), Some(Act::Nothing));
    let (body, foot) = inside.split_bottom(32.0);
    to_main_menu(ui, foot);
    if view.state.page == Page::Map {
        page::map_options(ui, view, body);
        return;
    }
    let rows = page::menu(view);
    if rows.is_empty() {
        forms::nothing(ui, body, "No Options");
        return;
    }
    forms::form(ui, view.state, ListId::Popup, body, &rows);
}

/// Whether `window` has a menu of its own, which the MENU key opens before the main menu.
pub(crate) const fn has_menu(window: &Popup) -> bool {
    matches!(
        window,
        Popup::Direct
            | Popup::Vnav
            | Popup::Plan(PlanWindow::Options(_) | PlanWindow::Stored(_) | PlanWindow::Navigator)
            | Popup::Tool(
                Tool::StoredPlans
                    | Tool::TrackLog
                    | Tool::SavedTrack(_)
                    | Tool::FlightLog
                    | Tool::FlightMap(..)
                    | Tool::WeightBalance
                    | Tool::UserPoints
            )
    )
}

/// The menu of the window beneath: what it offers besides its own buttons.
fn window_rows(view: &View<'_>) -> Vec<Row> {
    let mut beneath = view.state.popups.iter().rev();
    match beneath.find(|popup| **popup != Popup::WindowMenu) {
        Some(Popup::Direct) => super::direct::menu(view),
        Some(Popup::Tool(tool)) => super::tools::menu(view, *tool),
        Some(Popup::Plan(PlanWindow::Options(index) | PlanWindow::Stored(index))) => {
            super::stored::plan_menu(view, *index)
        }
        Some(Popup::Plan(PlanWindow::Navigator)) => page::plan_choices(view, Worked::Navigator),
        Some(Popup::Vnav) => super::vnav::menu(view),
        _ => Vec::new(),
    }
}

/// Draws it.
pub(super) fn of_window(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, window: Rect) {
    let inside = ui.window(window, "Options", Some(Act::Nothing));
    let (body, foot) = inside.split_bottom(32.0);
    let rows = window_rows(view);
    if rows.is_empty() {
        forms::nothing(ui, body, "No Options");
    }
    forms::form(ui, view.state, ListId::Popup, body, &rows);
    to_main_menu(ui, foot);
}

/// Every page of the present group.
pub(super) fn select_page(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, window: Rect) {
    let nearest = matches!(view.state.page, Page::Nearest(_));
    let title = if nearest {
        "Select Nearest Page"
    } else {
        "Select Page"
    };
    let inside = ui.window(window, title, Some(Act::Nothing));
    let pages = if nearest {
        nearest_pages(view.suite)
    } else {
        main_pages(view.suite)
    };
    const TALL: f32 = 96.0;
    for (index, page) in pages.into_iter().enumerate() {
        let wide = (inside.w - 3.0 * GAP) / 4.0;
        let cell = Rect::new(
            inside.x + (index % 4) as f32 * (wide + GAP),
            inside.y + (index / 4) as f32 * (TALL + GAP),
            wide,
            TALL,
        );
        let here = page == view.state.page;
        ui.button_body(cell, ButtonLook::default());
        symbols::page(ui.canvas, pt(cell.centre().x, cell.y + 34.0), 20.0, page);
        let name = Rect::new(cell.x, cell.y + 58.0, cell.w, 34.0);
        ui.lines(name, tile_name(page), bold(11.0, Theme::WHITE));
        if here {
            ui.canvas.frame(cell, 3.0, Theme::CYAN);
        }
        ui.hit(cell, Act::Show(page));
    }
}

/// The name of a page beneath its sign.
const fn tile_name(page: Page) -> &'static str {
    match page {
        Page::Charts => "Enroute\nCharts",
        Page::Plan => "Active\nFlight Plan",
        page => {
            let [name, _] = page_names(page);
            name
        }
    }
}

/// The tools.
pub(super) fn tools(ui: &mut Ui<'_, '_, Act>, area: Rect) {
    let open = |label: &str, popup: Popup| Tile::new(label, Act::Open(popup));
    let tiles = vec![
        open("Messages", Popup::Messages),
        open("Data\nLink", Popup::Hazard(HazardWindow::DataLink)),
        open("CAS\nMessages", Popup::Tool(Tool::CrewAlerts)),
        open("Database\nInformation", Popup::Tool(Tool::Databases)),
        open(
            "Screen\nCleaning",
            Popup::Tool(Tool::Cleaning { right: true }),
        ),
    ];
    forms::grid(ui, area, 3, 84.0, tiles);
}

/// The pages of the setup.
pub(super) fn setup(ui: &mut Ui<'_, '_, Act>, window: Rect) {
    let inside = ui.window(window, "Setup", Some(Act::Nothing));
    let tiles = [
        ("Data Bar", Setup::DataBar),
        ("Display", Setup::Display),
        ("Sound", Setup::Sound),
        ("Units", Setup::Units),
        ("Time", Setup::Time),
        ("Map", Setup::Map),
        ("Position", Setup::Position),
        ("Alarms", Setup::Alarms),
        ("Airspace", Setup::Airspace),
        ("Bluetooth", Setup::Devices),
        ("PFD", Setup::Pfd),
        ("XPDR", Setup::Transponder),
        ("Autopilot", Setup::Autopilot),
        ("Flight\nDirector", Setup::Director),
        ("Navigation", Setup::Navigation),
        ("Keyboard", Setup::Keyboard),
    ]
    .map(|(name, page)| Tile::new(name, Act::Open(Popup::Setup(page))));
    forms::grid(ui, inside, 3, 84.0, tiles.to_vec());
}
