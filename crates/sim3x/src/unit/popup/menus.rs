//! The menus.

use sim_glass::{ButtonLook, PageCaps, Rect, Theme, Ui, pt};

use sim3x_avionics::suite::fms::FlightPlan;

use super::super::View;
use super::super::act::{Act, Entry, HazardWindow, ListId, Page, PlanWindow, Popup, Setup, Tool};
use super::super::forms::{self, Row, Tile};
use super::super::pad::radio_name;
use super::super::page;
use super::super::planning::Worked;
use super::super::state::{main_pages, nearest_pages, page_names};
use super::super::style::bold;
use super::super::symbols;
use super::radios::fitted;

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
    let tune = |id| {
        let label = format!("{}\nRadio", radio_name(id));
        Tile::new(&label, Act::Enter(Entry::Frequency(id)))
    };
    let mut tiles: Vec<Tile> = fitted(view.suite, |_| true).map(tune).collect();
    tiles.extend([
        open("Audio\nPanel", Popup::Audio),
        Tile::new("XPDR", Act::Enter(Entry::Code)),
    ]);
    if view.suite.aircraft.has_own_autopilot() {
        tiles.push(open("Flight\nControls", Popup::ModeController));
    }
    tiles.extend([
        open("PFD", Popup::PfdOptions),
        Tile::new("Direct-To", Act::DirectTo),
    ]);
    if view.suite.aircraft.navigators.external {
        let navigator = Popup::Plan(PlanWindow::Navigator);
        tiles.push(open("GPS\nNavigator", navigator));
    }
    tiles.extend([
        open("VNAV", Popup::Vnav),
        open("Flight Plan\nList", Popup::Tool(Tool::StoredPlans)),
        open("User\nWaypoints", Popup::Tool(Tool::UserPoints)),
        open("User\nTimer", Popup::Timer),
        // With the instruments on the whole screen there is no page to put them on.
        open("Track\nLog", Popup::Tool(Tool::TrackLog)).enabled(view.state.split),
        open("Flight\nLog", Popup::Tool(Tool::FlightLog)).enabled(view.state.split),
        open("Weight &\nBalance", Popup::Tool(Tool::WeightBalance)),
    ]);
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
pub(super) fn to_main_menu(ui: &mut Ui<'_, '_, Act>, foot: Rect) {
    let middle = foot.centre();
    let key = Rect::centred(pt(middle.x - 62.0, middle.y), 48.0, 24.0);
    let grey = Theme::LABEL;
    ui.canvas.rounded(key, 5.0, None, Some((1.5, grey)));
    ui.canvas
        .text(key.centre(), bold(PageCaps::UNIT, grey), "MENU");
    let words = bold(PageCaps::ROW, Theme::WHITE).left();
    ui.canvas
        .text(pt(key.right() + 8.0, middle.y), words, "for Main Menu");
}

/// Height of the line that names the key for the main menu.
const FOOT: f32 = 32.0;

/// How high the window of a menu with `rows` is: it ends beneath the last of them.
fn tall(rows: &[Row]) -> f32 {
    let rows = rows.len().max(1) as f32;
    Ui::<Act>::window_tall(rows * forms::ROW + FOOT)
}

/// Size of the window with the page's own menu.
pub(super) fn page_size(view: &View<'_>) -> [f32; 2] {
    if view.state.page == Page::Map {
        return page::MAP_OPTIONS;
    }
    [550.0, tall(&page::menu(view))]
}

/// Size of the menu of the window beneath.
pub(super) fn window_size(view: &View<'_>) -> [f32; 2] {
    [420.0, tall(&window_rows(view))]
}

/// The page's own menu.
pub(super) fn page(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, window: Rect) {
    let [name, _] = page_names(view.state.page);
    let inside = ui.window(window, &format!("{name} Options"), Some(Act::Nothing));
    let (body, foot) = inside.split_bottom(FOOT);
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
        Some(Popup::Plan(PlanWindow::Navigator)) => {
            let mut rows = page::plan_choices(view, Worked::Navigator);
            rows.push(super::navigator::scale_row(view.suite));
            rows
        }
        Some(Popup::Vnav) => super::vnav::menu(view),
        _ => Vec::new(),
    }
}

/// Draws it.
pub(super) fn of_window(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, window: Rect) {
    let inside = ui.window(window, "Options", Some(Act::Nothing));
    let (body, foot) = inside.split_bottom(FOOT);
    let rows = window_rows(view);
    if rows.is_empty() {
        forms::nothing(ui, body, "No Options");
    }
    forms::form(ui, view.state, ListId::Popup, body, &rows);
    to_main_menu(ui, foot);
}

/// Size of the window with the pages, page 28 of the guide.
pub(super) const SELECT_PAGE: [f32; 2] = [549.0, 453.0];

/// Every page of the present group.
pub(super) fn select_page(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, window: Rect) {
    let nearest = matches!(view.state.page, Page::Nearest(_));
    let title = if nearest {
        "Select Nearest Page"
    } else {
        "Select Page"
    };
    ui.window(window, title, Some(Act::Nothing));
    let pages = if nearest {
        nearest_pages(view.suite)
    } else {
        main_pages(view.suite)
    };
    for (index, page) in pages.into_iter().enumerate() {
        let (column, row) = ((index % 4) as f32, (index / 4) as f32);
        let at = [19.5 + column * 135.7, 48.0 + row * 140.4];
        let cell = window.part(at, [104.0, 104.0]);
        let here = page == view.state.page;
        ui.button_body(cell, ButtonLook::default());
        let name = tile_name(page);
        // A name of two lines leaves less room for the sign.
        let (sign, half, beneath) = if name.contains('\n') {
            (35.0, 25.0, 82.0)
        } else {
            (45.0, 30.0, 90.7)
        };
        let middle = cell.centre().x;
        symbols::page(ui.canvas, pt(middle, cell.y + sign), half, page);
        let words = Rect::centred(pt(middle, cell.y + beneath), cell.w - 8.0, 36.0);
        ui.lines(words, name, bold(PageCaps::LABEL, Theme::WHITE));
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
pub(super) fn setup(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, window: Rect) {
    let inside = ui.window(window, "Setup", Some(Act::Nothing));
    let own = view.suite.aircraft.has_own_autopilot();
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
        ("Engine", Setup::Engine),
    ]
    .into_iter()
    .filter(|(_, page)| own || !matches!(page, Setup::Autopilot | Setup::Director))
    .map(|(name, page)| Tile::new(name, Act::Open(Popup::Setup(page))));
    forms::grid(ui, inside, 3, 84.0, tiles.collect());
}
