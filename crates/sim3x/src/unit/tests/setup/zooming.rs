//! The keys on a map that change its range, as they are set up.

use sim3x_avionics::suite::settings::Inset;

use super::super::bezel::set_display;
use super::Crew;
use crate::unit::Key;
use crate::unit::act::waypoint_tab::CHARTS;
use crate::unit::act::{Act, DraftAct, HazardAct, MapAct, Nearest, Page, Popup, Tabs, Tool};
use crate::unit::state::ChartAct;

/// Brings a map in sight.
type Shows = fn(&mut Crew);

fn show(crew: &mut Crew, page: Page) {
    crew.unit.state.show(page);
    crew.pass(0.5);
}

/// Everything with keys that change its range.
const MAPS: [(&str, Shows); 14] = [
    ("map", |crew| show(crew, Page::Map)),
    ("charts", |crew| show(crew, Page::Charts)),
    ("terrain", |crew| show(crew, Page::Terrain)),
    ("weather", |crew| show(crew, Page::Weather)),
    ("traffic", |crew| show(crew, Page::Traffic)),
    ("plan", |crew| show(crew, Page::Plan)),
    ("waypoint", |crew| show(crew, Page::Waypoint)),
    ("nearest", |crew| show(crew, Page::Nearest(Nearest::Vor))),
    ("direct to", |crew| crew.key(Key::DirectTo)),
    ("beside the compass", |crew| {
        crew.flier.suite.settings.pfd.insets = [Inset::Map, Inset::Traffic];
        crew.unit.state.split = false;
        crew.pass(0.5);
    }),
    ("terminal chart", |crew| {
        show(crew, Page::Waypoint);
        crew.tap(&Act::Tab(Tabs::Waypoint, CHARTS));
    }),
    ("terminal chart on the whole page", |crew| {
        show(crew, Page::Waypoint);
        crew.tap(&Act::Tab(Tabs::Waypoint, CHARTS));
        crew.tap(&Act::Chart(ChartAct::Expand));
    }),
    ("plan that is changed", |crew| {
        crew.on_own_plan();
        show(crew, Page::Plan);
        crew.key(Key::Menu);
        crew.tap(&Act::Draft(DraftAct::Begin));
    }),
    ("flight in the log", |crew| {
        crew.pass(150.0);
        crew.open(Popup::Tool(Tool::FlightMap(0, 0)));
    }),
];

fn zooms(act: &Act) -> bool {
    match act {
        Act::Map(MapAct::Zoom(_))
        | Act::Hazard(HazardAct::ZoomTraffic(_))
        | Act::Chart(ChartAct::Zoom(_))
        | Act::ZoomInset(..)
        | Act::ZoomBeside(_) => true,
        Act::Instead(Popup::Tool(Tool::FlightMap(_, steps))) => *steps != 0,
        _ => false,
    }
}

#[test]
fn zoom_buttons_are_hidden_from_every_map() {
    for (name, bring) in MAPS {
        let mut crew = Crew::aboard();
        bring(&mut crew);
        assert!(crew.offers(zooms), "{name}");
        for shown in [false, true] {
            set_display(&mut crew, |display| display.zoom_buttons = shown);
            assert_eq!(crew.offers(zooms), shown, "{name}");
        }
    }
}
