use alloc::string::ToString;
use alloc::vec;

use super::{AirportFrequency, COMMON_TRAFFIC, FrequencyUse, NavDb, PlaceName, place_name, region};
use crate::demo::World;

#[test]
fn a_name_that_is_too_long_is_cut_in_whole_letters() {
    assert_eq!(place_name("TEST FIELD"), "TEST FIELD");
    let whole = "N".repeat(128);
    assert_eq!(place_name(&whole), whole.as_str());
    assert_eq!(place_name(&(whole.clone() + "O")), whole.as_str());
    // The letter in the way of the end has two bytes.
    let before = "N".repeat(127);
    assert_eq!(place_name(&(before.clone() + "\u{d6}")), before.as_str());
    assert_eq!(region(""), "");
    assert_eq!(place_name(""), PlaceName::EMPTY);
}

#[test]
fn the_core_is_asked_about_an_airport_and_its_own_frequency_comes_back() {
    let mut airport = World::default().airport("KTST").unwrap();
    let localizer = airport.approach_localizer("ILS 09", "09").unwrap();
    assert_eq!(localizer.service, "ILS 09");
    assert_eq!(airport.approach_localizer("ILS 27", "27"), None);
    assert!(airport.called().unwrap().is_common());
    // Of two that are called the same the first is meant.
    let tower = |khz| AirportFrequency {
        service: "Tower".to_string(),
        khz,
        usable: FrequencyUse::TalkAndListen,
        part_time: false,
        notes: vec![COMMON_TRAFFIC.to_string()],
    };
    airport.frequencies.extend([tower(118_100), tower(118_200)]);
    assert_eq!(airport.called().unwrap().khz, 118_100);
}
