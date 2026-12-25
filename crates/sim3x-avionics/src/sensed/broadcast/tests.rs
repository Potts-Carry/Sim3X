//! What airports read out.

use std::string::String;
use std::vec::Vec;

use super::*;
use crate::command::{Command, RadioCommand, TunerId};
use crate::demo::{FIELD, Flier, World};
use crate::navdata::NavDb;

/// The words as they are heard, a full stop for every pause.
fn heard(words: &[Word]) -> String {
    let said = |word: &Word| match word {
        Word::Digit(digit) => std::format!("{digit}"),
        Word::Letter(letter) => std::format!("{letter}"),
        Word::Saying(saying) => std::format!("{saying:?}"),
        Word::Pause => ".".into(),
    };
    words.iter().map(said).collect::<Vec<_>>().join(" ")
}

fn report() -> Metar {
    Metar {
        ident: "KTST".into(),
        at: FIELD,
        text: "METAR KTST 231553Z AUTO 24018G27KT 2 1/2SM -RA OVC035 M03/M05 A2992".into(),
        ceiling_ft: Some(3_520.0),
        visibility_sm: Some(2.5),
        wind_deg: Some(229.0),
        wind_kt: 17.6,
        gust_kt: Some(27.0),
        altimeter_inhg: Some(29.92),
        temperature_c: Some(-3.2),
        dewpoint_c: Some(-5.0),
        age_min: 0.0,
    }
}

fn automatic(report: &Metar) -> String {
    let bulletin = Bulletin {
        report,
        utc_min: 15 * 60 + 53,
        variation_deg: -11.0,
        tower: None,
    };
    heard(&bulletin.words())
}

#[test]
fn an_automated_station_reads_out_what_it_measures() {
    assert_eq!(
        automatic(&report()),
        "K T S T Airport AutomatedObservation . 1 5 5 3 Z . Wind 2 4 0 At 1 8 Gusting 2 7 . \
         Visibility 2 OneHalf . Rain . Ceiling 3 Thousand 5 Hundred . \
         Temperature Minus 3 DewPoint Minus 5 . Altimeter 2 9 9 2 ."
    );
}

#[test]
fn a_quiet_day_is_read_out_in_a_few_words() {
    let quiet = Metar {
        text: String::new(),
        ceiling_ft: None,
        visibility_sm: Some(10.0),
        wind_deg: None,
        wind_kt: 2.0,
        gust_kt: None,
        ..report()
    };
    let said = automatic(&quiet);
    assert!(
        said.contains(". Wind Calm . Visibility 1 0 . SkyClear . "),
        "{said}"
    );
}

#[test]
fn thin_clouds_are_told_before_the_ceiling() {
    let mut layered = Metar {
        text: "KTST 231853Z 13009KT 10SM FEW007 SCT120 BKN145 15/07 A3001".into(),
        ceiling_ft: Some(14_500.0),
        ..report()
    };
    let said = automatic(&layered);
    let clouds = ". Few 7 Hundred . Scattered 1 2 Thousand . Ceiling 1 4 Thousand 5 Hundred .";
    assert!(said.contains(clouds), "{said}");
    layered.ceiling_ft = None;
    let said = automatic(&layered);
    assert!(
        said.contains("Scattered 1 2 Thousand . Temperature"),
        "{said}"
    );
}

#[test]
fn a_wind_and_a_visibility_are_said_as_pilots_say_them() {
    let wind = |deg, kt| {
        let said = automatic(&Metar {
            wind_deg: deg,
            wind_kt: kt,
            gust_kt: None,
            ..report()
        });
        let after = said.split_once("Wind ").unwrap().1;
        String::from(after.split_once(" .").unwrap().0)
    };
    assert_eq!(wind(Some(349.0), 9.0), "3 6 0 At 9", "north is not zero");
    assert_eq!(wind(Some(359.0), 9.0), "0 1 0 At 9", "it is magnetic");
    assert_eq!(wind(None, 6.0), "Variable At 6");
    let seen = |miles| {
        let said = automatic(&Metar {
            visibility_sm: Some(miles),
            ..report()
        });
        let after = said.split_once("Visibility ").unwrap().1;
        String::from(after.split_once(" .").unwrap().0)
    };
    assert_eq!(seen(0.1), "LessThan OneQuarter");
    assert_eq!(seen(0.8), "ThreeQuarters");
    assert_eq!(seen(1.3), "1 OneQuarter");
    assert_eq!(seen(6.5), "6");
}

#[test]
fn a_tower_adds_the_letter_and_the_runway_that_faces_the_wind() {
    let world = World::default();
    let airport = world.airport("KTST").unwrap();
    let runway = |wind| Terminal::of(&airport, 0, wind).runway;
    assert_eq!([runway(Some(80.0)), runway(Some(250.0))], ["09", "27"]);
    let letter = |minute| Terminal::of(&airport, minute, None).letter;
    let observed = Terminal::observed(16 * 60 + 5);
    assert_eq!(observed, 15 * 60 + 53);
    assert_eq!(Terminal::observed(observed), observed);
    assert_eq!(letter(observed), 'Q');
    assert_eq!(letter(observed + 60), 'R');
    assert_eq!(letter(observed + 10 * 60), 'A', "Z is followed by A");
    let report = report();
    let bulletin = Bulletin {
        report: &report,
        utc_min: 953,
        variation_deg: 0.0,
        tower: Some(Terminal {
            letter: 'Q',
            runway: "24L",
        }),
    };
    let said = heard(&bulletin.words());
    assert!(
        said.starts_with("K T S T Airport Information Q ."),
        "{said}"
    );
    assert!(
        said.ends_with("RunwayInUse 2 4 Left . AdviseYouHave Q ."),
        "{said}"
    );
}

#[test]
fn a_radio_receives_the_broadcast_it_is_tuned_to() {
    let mut flier = Flier::touring();
    let airport = flier.world.airport("KTST").unwrap();
    let sent = airport.frequencies.iter().find(|f| f.is_automatic());
    let khz = sent.unwrap().khz;
    flier.send(Command::Radio(RadioCommand::Active(TunerId::Com(1), khz)));
    flier.send(Command::Radio(RadioCommand::Standby(TunerId::Com(0), khz)));
    flier.fly(0.2);
    let sensed = &flier.suite.sensed;
    let [first, second] = &sensed.broadcasts;
    assert!(first.active.is_empty() && !first.standby.is_empty());
    assert_eq!(second.active, first.standby);
    assert!(heard(&second.active).starts_with("K T S T Airport Information"));
    assert_eq!(sensed.com_receiving, [false, true]);
}
