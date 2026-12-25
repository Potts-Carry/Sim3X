//! Where the main menu and the setup have their buttons, after the maker's pictures.

use sim_glass::Rect;

use sim3x_avionics::command::TunerId;

use super::super::crew::Crew;
use super::super::ink::{Ink, Word};
use super::super::painted::{Mark, Shape};
use super::{assert_near, placed};
use crate::unit::act::{Act, Entry, HazardWindow, Popup, Setup, Tool};

const PAGE: Rect = Rect::new(720.0, 60.0, 560.0, 686.0);

/// What the open menu has in letters. The page beneath it is lettered before its title.
fn lettered(crew: &Crew) -> Vec<Word> {
    let words = Ink::of(crew.frame()).words;
    let head = Rect::new(PAGE.x, PAGE.y, PAGE.w, 41.0);
    let title = words.iter().rposition(|word| head.contains(word.at));
    words.into_iter().skip(title.unwrap()).collect()
}

/// The buttons of the open menu by the lines of their names, from its upper left.
fn buttons(crew: &Crew) -> Vec<(String, Rect)> {
    let words = lettered(crew);
    let body = Rect::new(PAGE.x, PAGE.y + 42.0, PAGE.w, PAGE.h - 42.0);
    // What lies beneath the menu is before it.
    let hits = &crew.unit.hits;
    let menu = hits.iter().rposition(|hit| hit.action == Act::Nothing);
    let hits = hits.iter().skip(menu.unwrap()).map(|hit| hit.rect);
    let tiles = hits.filter(|rect| rect.w < 200.0 && body.contains(rect.centre()));
    tiles
        .map(|rect| {
            let name = words.iter().filter(|word| rect.contains(word.at));
            // The number of a radio is a part of its sign.
            let name = name.filter(|word| word.text.len() > 1);
            let name = name.map(|word| word.text.as_str()).collect::<Vec<_>>();
            (name.join(" "), rect)
        })
        .collect()
}

/// The picture of the menu has these in this order. What else ours has stands between them.
#[test]
fn the_main_menu_has_the_entries_of_the_picture_in_its_order() {
    let radio = |number| Act::Enter(Entry::Frequency(TunerId::Com(number)));
    let tool = |tool| Act::Instead(Popup::Tool(tool));
    let order = [
        radio(0),
        radio(1),
        Act::Enter(Entry::Code),
        tool(Tool::FlightLog),
        tool(Tool::StoredPlans),
        Act::Instead(Popup::Vnav),
        tool(Tool::TrackLog),
        Act::Instead(Popup::Timer),
        tool(Tool::UserPoints),
        tool(Tool::WeightBalance),
        Act::Instead(Popup::Hazard(HazardWindow::DataLink)),
        Act::Open(Popup::Tool(Tool::More)),
        Act::Open(Popup::SetupMenu),
    ];
    let mut crew = Crew::aboard();
    crew.open(Popup::MainMenu);
    let mut last = 0;
    for act in order {
        // The last row is below the foot of the page until the menu is drawn up.
        if !crew.offers(|other| *other == act) {
            crew.finger(&[600.0, 500.0, 400.0].map(|y| sim_glass::pt(1000.0, y)));
            last = 0;
        }
        let hits = &crew.unit.hits;
        let place = hits.iter().position(|hit| hit.action == act).unwrap();
        assert!(place > last, "{act:?}");
        last = place;
    }
}

/// The picture shows the menu on a page 530 pixels wide, and the manual of the installation
/// on one of 640: both have four buttons, each in the middle of a fourth of the width.
#[test]
fn the_menus_have_their_buttons_as_in_the_pictures() {
    for menu in [Popup::MainMenu, Popup::SetupMenu] {
        let mut crew = Crew::aboard();
        crew.open(menu.clone());
        let buttons = buttons(&crew);
        assert_eq!(buttons.len(), 16, "{menu:?}");
        for (index, (name, rect)) in buttons.iter().enumerate() {
            let [column, row] = [index % 4, index / 4].map(|place| place as f32);
            let place = [11.0 + column * 140.0, 58.0 + row * 160.0, 118.0, 136.0];
            let found = [rect.x - PAGE.x, rect.y - PAGE.y, rect.w, rect.h];
            assert_near(name, found, place);
        }
    }
}

#[test]
fn a_name_stands_at_the_foot_of_its_button_and_its_sign_above_it() {
    for menu in [Popup::MainMenu, Popup::SetupMenu, Popup::Tool(Tool::More)] {
        let mut crew = Crew::aboard();
        crew.open(menu.clone());
        let words = lettered(&crew);
        let marks = crew.painted();
        for (name, button) in buttons(&crew) {
            assert!(!name.is_empty(), "{menu:?} {button:?}");
            let last = name.split(' ').next_back().unwrap();
            let words = words.iter().filter(|word| button.contains(word.at));
            let foot = words.map(|word| word.at.y).fold(0.0, f32::max) - button.y;
            assert!((foot - 117.5).abs() <= 1.0, "{last} {foot}");
            // Between the light at the head of the button and the name.
            let above = Rect::new(button.x + 8.0, button.y + 24.0, button.w - 16.0, 66.0);
            let within = |mark: &&Mark| {
                let inside = mark.at.iter().all(|at| above.contains(*at));
                inside && !matches!(mark.shape, Shape::Word(_))
            };
            let sign = marks.iter().filter(within).count();
            assert!(sign > 2, "{menu:?} {name}: {sign}");
        }
    }
}

/// Pages 278, 363 and 386 have a sign before the title, as every page of the setup.
#[test]
fn a_page_of_the_setup_has_the_sign_of_its_button_before_its_title() {
    let titles = [
        (Setup::DataBar, "Data Bar Setup"),
        (Setup::Units, "Units Setup"),
        (Setup::Map, "Map Setup"),
        (Setup::Position, "Position Setup"),
        (Setup::Devices, "Bluetooth Setup"),
        (Setup::Autopilot, "Autopilot Setup"),
    ];
    for (page, title) in titles {
        let mut crew = Crew::aboard();
        crew.open(Popup::Setup(page));
        let words = Ink::of(crew.frame()).words;
        let word = words.iter().find(|word| word.text == title).unwrap();
        let before = Rect::new(word.at.x - 60.0, PAGE.y + 2.0, 54.0, 37.0);
        let marks = crew.painted();
        let sign = |mark: &&Mark| mark.at.iter().all(|at| before.contains(*at));
        assert!(marks.iter().filter(sign).count() > 5, "{title}");
    }
}

#[test]
fn the_logs_are_offered_beside_a_page_only() {
    let mut crew = Crew::aboard();
    let log = |act: &Act| *act == Act::Instead(Popup::Tool(Tool::FlightLog));
    crew.open(Popup::MainMenu);
    assert_near(
        "Flight Log",
        placed(&crew, PAGE, log),
        [431.0, 218.0, 118.0, 136.0],
    );
    crew.unit.state.popups.clear();
    crew.unit.state.split = false;
    crew.open(Popup::MainMenu);
    assert!(!crew.offers(log));
}
