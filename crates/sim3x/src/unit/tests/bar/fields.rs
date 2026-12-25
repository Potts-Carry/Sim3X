//! The data fields of the bar along the top, and those that only a page has.

use sim_glass::{Rect, Theme};

use sim3x_avionics::aircraft::c172s;
use sim3x_avionics::command::{Command, RadioCommand, TunerId};
use sim3x_avionics::suite::settings::{DataField, FlightField};

use super::super::crew::Crew;
use super::super::ink::Ink;
use super::{choose, on_bar, order, send, set_bar, shown_fields};
use crate::unit::Key;
use crate::unit::act::{Act, FieldPlace, Popup, Setup};

#[test]
fn the_values_of_the_bar_are_as_high_as_its_frequencies_however_many_there_are() {
    let mut crew = Crew::aboard();
    let bar = Rect::new(0.0, 0.0, 1_280.0, 60.0);
    for most in 1..=8 {
        set_bar(&mut crew, |bar| bar.most_fields = most);
        let ink = Ink::of(crew.frame());
        let words: Vec<_> = ink.words_in(bar).collect();
        let frequency = words.iter().find(|word| word.text == "122.800").unwrap();
        let magenta = words.iter().filter(|word| word.colour == Theme::MAGENTA);
        let values: Vec<_> = magenta.filter(|word| word.text.len() > 1).collect();
        assert_eq!(values.len(), shown_fields(&crew));
        for value in values {
            let apart = (value.size - frequency.size).abs();
            assert!(apart < 0.01, "{} of {most}", value.text);
        }
    }
}

#[test]
fn as_many_fields_are_shown_as_were_set_up_beside_the_receivers() {
    let mut crew = Crew::aboard();
    for index in (0..8).rev() {
        choose(&mut crew, "Max Displayed Field Count", index);
        let count = index + 1;
        // Eight of the widest do not fit at their full height, and it is the most that is set.
        assert_eq!(shown_fields(&crew), count.min(7));
        // The fields that were asked for come before the receivers.
        assert_eq!(order(&crew).contains(&"NAV 1"), count <= 4, "{count}");
        assert_eq!(order(&crew).contains(&"NAV 2"), count <= 1, "{count}");
        assert!(on_bar(&crew, &Act::Open(Popup::Audio)).is_some());
    }
    crew.flier
        .send(Command::Radio(RadioCommand::Hear(TunerId::Nav(0), true)));
    crew.look();
    assert_eq!(crew.marked("ID"), 1, "its identification is heard");
    let before = crew.flier.suite.radios.nav[0].clone();
    crew.tap(&send(RadioCommand::Swap(TunerId::Nav(0))));
    let after = &crew.flier.suite.radios.nav[0];
    assert_eq!(after.active_khz, before.standby_khz);
}

/// Puts `field` in the first place of the bar by way of its list.
fn put_first(crew: &mut Crew, field: DataField) {
    crew.open(Popup::Setup(Setup::DataBar));
    let first = Act::Open(Popup::Field(FieldPlace::Bar(0)));
    crew.reach(|act| *act == first);
    crew.tap(&first);
    crew.reach(|act| *act == Act::Field(field));
    crew.tap(&Act::Field(field));
    crew.key(Key::Back);
    assert_eq!(crew.top(), None);
}

#[test]
fn the_bar_offers_the_fields_of_its_own_list() {
    let aircraft = c172s("N642SP");
    let labels: Vec<&str> = DataField::of_the_bar(&aircraft)
        .map(DataField::label)
        .collect();
    let mut sorted = labels.clone();
    sorted.sort_unstable();
    let wanted = [
        "AGL",
        "BRG",
        "CLG",
        "CLM",
        "DA",
        "DIST",
        "DISTD",
        "DTK",
        "ECO",
        "EDR",
        "ESA",
        "ETA",
        "ETAD",
        "ETE",
        "ETED",
        "ETV",
        "Emergency",
        "FF",
        "FL",
        "FLT",
        "FOD",
        "G",
        "GPS ALT",
        "GR",
        "GS",
        "ISA",
        "LCL",
        "MACH",
        "MSA",
        "OAT",
        "RAT",
        "REM",
        "TRK",
        "USD",
        "UTC",
        "VSR",
        "WPT",
        "WX ALTIM",
        "WX WIND",
        "XTK",
    ];
    assert_eq!(sorted, wanted);
    let mut crew = Crew::aboard();
    // The fields of the other places could be the same.
    choose(&mut crew, "Max Displayed Field Count", 0);
    for field in DataField::of_the_bar(&aircraft) {
        put_first(&mut crew, field);
        assert_eq!(crew.flier.suite.settings.data_bar.fields[0], field);
        let label = field.label();
        let bar = crew.words(label).into_iter();
        assert_eq!(
            bar.filter(|mark| mark.middle().y < 34.0).count(),
            1,
            "{label}"
        );
    }
}

#[test]
fn the_page_has_fields_that_the_bar_does_not() {
    let aircraft = c172s("N642SP");
    let bar: Vec<DataField> = DataField::of_the_bar(&aircraft).collect();
    let more: Vec<&str> = DataField::of_the_page(&aircraft)
        .filter(|field| !bar.contains(field))
        .map(DataField::label)
        .collect();
    for label in ["CTS", "SUNRISE", "SUNSET", "VS"] {
        assert!(more.contains(&label), "{label} {more:?}");
    }
    assert_eq!(more.len(), 9, "{more:?}");
    let page: Vec<DataField> = DataField::of_the_page(&aircraft).collect();
    let load = DataField::Flight(FlightField::Load);
    for only_bar in [load, DataField::Emergency] {
        assert!(bar.contains(&only_bar) && !page.contains(&only_bar));
    }
}
