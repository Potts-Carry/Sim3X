//! A program that goes through the pages finds what a finger can, by lasting names.

use super::crew::Crew;
use crate::unit::act::{Act, Popup, Setup, Tabs, Tool};
use crate::unit::{Key, Reach, command_name, words};
use sim3x_avionics::command::{Command, Select, Setting};

#[test]
fn a_touch_where_something_is_said_to_be_does_what_it_is_called() {
    let mut crew = Crew::aboard();
    crew.key(Key::Menu);
    crew.key(Key::Menu);
    let menu = crew.unit.moment();
    assert_eq!(crew.unit.place(), "MainMenu");
    let entries = crew.unit.touchables();
    let own = entries.iter().filter(|entry| entry.own);
    let mut opened = 0;
    for entry in own.filter(|entry| entry.reach == Reach::Touch) {
        let Some(window) = entry.name.strip_prefix("Instead ") else {
            continue;
        };
        crew.unit.go_to(&menu);
        crew.finger(&[entry.at]);
        assert!(crew.unit.place().starts_with(window), "{}", entry.name);
        opened += 1;
    }
    assert!(opened > 5, "{entries:?}");
}

#[test]
fn a_display_goes_back_to_what_it_had_open() {
    let mut crew = Crew::aboard();
    crew.open(Popup::Setup(Setup::Units));
    let units = crew.unit.moment();
    assert!(crew.unit.is_at(&units));
    crew.key(Key::Back);
    assert!(!crew.unit.is_at(&units));
    crew.unit.go_to(&units);
    assert!(crew.unit.is_at(&units));
    crew.look();
    assert_eq!(crew.unit.place(), "Setup(Units)");
}

#[test]
fn a_name_holds_no_value_of_the_flight() {
    let heading = Command::Select(Select::Heading(271.5));
    assert_eq!(command_name(&heading), "Select(Heading(_))");
    let turned = Command::Select(Select::TurnHeading(-1));
    assert_eq!(command_name(&turned), "Select(TurnHeading(-1))");
    let settings = Crew::aboard().flier.suite.settings.clone();
    let units = Command::Set(Setting::Units(settings.units));
    assert_eq!(command_name(&units), "Set(Units(Units))");

    let mut crew = Crew::aboard();
    crew.open(Popup::Tool(Tool::FlightMap(3, -2)));
    assert_eq!(crew.unit.place(), "Tool(FlightMap(_, _))");
}

#[test]
fn a_tab_is_part_of_the_place_and_tells_that_it_is_chosen() {
    let mut crew = Crew::aboard();
    crew.open(Popup::Setup(Setup::Map));
    let first = crew.unit.place();
    let tab = |crew: &Crew, chosen| {
        let mut all = crew.unit.touchables().into_iter();
        all.find(|one| one.name.starts_with("Tab(MapSetup") && one.chosen == chosen)
    };
    assert_eq!(tab(&crew, true).unwrap().name, "Tab(MapSetup, 0)");
    crew.tap_on(|act| matches!(act, Act::Tab(Tabs::MapSetup, index) if *index > 0));
    assert_ne!(crew.unit.place(), first);
}

#[test]
fn the_words_of_a_frame_are_told_once_without_their_rims() {
    let mut crew = Crew::aboard();
    crew.key(Key::Menu);
    crew.key(Key::Menu);
    let said = words(crew.frame());
    let times = said.iter().filter(|word| word.text == "Main Menu").count();
    assert_eq!(times, 1);
}
