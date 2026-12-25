//! What this database gives, all the way to the pages of the display.

use std::collections::BTreeMap;

use sim_glass::Theme;
use sim3x_avionics::command::Command;
use sim3x_avionics::demo::Flier;
use sim3x_avionics::earth::LatLon;
use sim3x_avionics::navdata::NavDb;
use sim3x_avionics::suite::fms::{PlanCommand, PlanEdit};

use crate::fixtures::{Directory, Shelf, airport_directory, airspace_archive, described};
use crate::{Parts, Sim3xNavDb};

#[path = "../../sim3x-aircraft/src/tests/shown/screen.rs"]
mod screen;

use screen::{ALL, PAGE, Page, Screen};

const WILMINGTON: LatLon = LatLon::new(39.6787, -75.6066);

/// An aircraft at `at` with the airport in its plan, which the pages then open at.
fn flier(db: &Sim3xNavDb, at: LatLon) -> Flier {
    let mut flier = Flier::at(0.0, 0.0, 0.0);
    flier.at = at;
    let airport = Box::new(db.airport("KILG").unwrap().point);
    flier.send(Command::Plan(PlanCommand::Edit(PlanEdit::Insert(
        0, airport,
    ))));
    flier.fly(0.1);
    flier
}

const CHANNELS: &str = r#"{"places":[[["KILG","ILG"],39.6787,-75.6066,"",[]]],"stations":[],"outlets":[],
"channels":{"ILG":[["126.0","LCL/P","WILMINGTON","","0630-2300",""],
  ["123.95","ILG ASOS","","","",""],["122.95","UNICOM","","","",""],
  ["118.35","APCH/P DEP/P","PHILADELPHIA","","24",""],["122.1R","DUPONT RCO","","","",""]]},
"localizers":{"ILG":[["01","ILG","LS","I",110.3,13.1]]}}"#;

#[test]
fn an_airport_tells_its_services_its_landing_aids_and_its_time() {
    let db = Sim3xNavDb::from_parts_that_read(Parts {
        airport_directory: Some(airport_directory(&[], Some(CHANNELS))),
        ..Parts::default()
    });
    let flier = flier(&db, WILMINGTON);
    let aboard: screen::Aboard<'_> = (&flier.suite, &db);
    let mut screen = Screen::on(Page::Waypoint, aboard);
    let words = screen.words(PAGE);
    assert!(
        words.iter().any(|word| word.starts_with("UTC-5")),
        "{words:?}"
    );
    screen.tab("Freq", aboard);
    let words = screen.words(PAGE);
    for (service, tuned) in [
        ("ASOS  RX", "123.950"),
        ("Tower  PT  *", "126.000"),
        ("Unicom", "122.950"),
        ("Approach  *", "118.350"),
        ("Departure  *", "118.350"),
        ("Other  TX  *", "122.100"),
        ("ILS 01", "110.30"),
    ] {
        let row = words.iter().position(|word| word.starts_with(service));
        let row = row.unwrap_or_else(|| panic!("{service} in {words:?}"));
        assert_eq!(words[row + 1], tuned, "{service}");
    }
}

/// The middle of the airspaces, and their corners.
const MIDDLE: LatLon = LatLon::new(40.9, -76.0);
const CORNERS: [f64; 4] = [40.8, -76.1, 41.0, -75.9];

#[test]
fn an_airspace_of_every_class_is_on_the_map_with_a_line_of_its_own() {
    let class = |class: &'static str, floor| Shelf {
        corners: CORNERS,
        words: vec![
            ("airspace_key", "TST"),
            ("ident", "TST"),
            ("name", "TESTVILLE"),
            ("class", class),
            ("local_type", class),
            ("part", "full"),
            ("lower_datum", if floor == 0 { "sfc" } else { "msl" }),
            ("upper_datum", "msl"),
        ],
        numbers: vec![("lower_ft", floor), ("upper_ft", 6_000)],
    };
    let area = |kind: &str| {
        let square = "[[40.8,-76.1],[40.8,-75.9],[41.0,-75.9],[41.0,-76.1],[40.8,-76.1]]";
        let limits = r#"[0,"SFC"],[6000,"MSL"]"#;
        format!(r#"{{"effective":"2026/12/23","areas":[["TEST","{kind}",{limits},{square}]]}}"#)
    };
    let drawn = |shelves: &[Shelf], areas: Option<String>| {
        let db = Sim3xNavDb::from_parts_that_read(Parts {
            airspace: Some(airspace_archive(shelves)),
            airspace_areas: areas.map(String::into_bytes),
            ..Parts::default()
        });
        let flier = flier(&db, MIDDLE);
        let screen = Screen::on(Page::Map, (&flier.suite, &db));
        screen.paints(PAGE)
    };
    // The archive has to have something, which here is far below.
    let far = || Shelf {
        corners: [30.0, -76.1, 30.2, -75.9],
        ..class("D", 0)
    };
    let bare = drawn(&[far()], None);
    // Classes B and E have one symbol, every other of these has its own.
    let mut seen: Vec<(&str, Vec<_>)> = Vec::new();
    for (name, symbol) in [
        ("B", "B, E"),
        ("C", "C"),
        ("D", "D"),
        ("E", "B, E"),
        ("R", "restricted"),
        ("TRSA", "radar service"),
        ("MODE-C", "veil"),
        ("ADIZ", "identification"),
    ] {
        let there = match name {
            "TRSA" | "MODE-C" | "ADIZ" => drawn(&[far()], Some(area(name))),
            _ => drawn(&[class(name, 0)], None),
        };
        let more = |(paint, points): (&([u8; 4], u32), &usize)| {
            (*points > bare.get(paint).copied().unwrap_or(0)).then_some(*paint)
        };
        let line: Vec<_> = there.iter().filter_map(more).collect();
        assert!(!line.is_empty(), "{name} is not drawn");
        for (other, others) in &seen {
            assert_eq!(*others == line, *other == symbol, "{name} beside {other}");
        }
        seen.push((symbol, line));
    }
}

/// The charts of the airport, the diagram among them drawn to scale, in an archive of `cycle`.
fn charts(folder: &Directory, cycle: &str) -> Sim3xNavDb {
    let list = format!(
        r#"{{"name":"Terminal charts, AIRAC {cycle}","airports":{{"KILG":[
{{"name":"AIRPORT DIAGRAM","kind":"airport_diagram","corners":[0.08,1.0,0.0,1.05],
"scale":{{"centre":[39.6787,-75.6066],"across":[0.5,0.0,15.0,0.0,0.0,0.0],
"down":[0.5,-15.0,0.0,0.0,0.0,0.0],"within":[0.1,0.1,0.9,0.9],"insets":[]}}}},
{{"name":"ILS OR LOC RWY 01","kind":"approach","corners":[0.08,1.1,0.0,1.15]}},
{{"name":"TAKEOFF MINIMUMS","kind":"minimums","corners":[0.08,1.2,0.0,1.25]}},
{{"name":"ALTERNATE MINIMUMS","kind":"minimums","corners":[0.08,1.3,0.0,1.35]}}]}}}}"#
    );
    let tiles = BTreeMap::from([(5_592_405, vec![1, 2, 3])]);
    folder.write("terminal_charts.pmtiles", &described(12, &list, &tiles));
    Sim3xNavDb::open(std::slice::from_ref(&folder.0))
}

#[test]
fn the_charts_of_an_airport_are_on_its_page_with_the_aircraft_and_the_minimums() {
    let folder = Directory::new("shown-charts");
    let db = charts(&folder, "2612");
    let on_diagram = |at: LatLon| {
        let flier = flier(&db, at);
        let aboard: screen::Aboard<'_> = (&flier.suite, &db);
        let mut screen = Screen::on(Page::Waypoint, aboard);
        screen.tab("Charts", aboard);
        let aircraft = screen.marks(PAGE, Theme::MAGENTA);
        screen.tap(screen.place_of("AIRPORT DIAGRAM", PAGE), aboard);
        for name in ["TAKEOFF MINIMUMS", "ALTERNATE MINIMUMS"] {
            assert!(screen.words(ALL).contains(&name), "{:?}", screen.words(ALL));
        }
        aircraft
    };
    // Other things on the page are magenta wherever the aircraft is.
    let [there, elsewhere] = [WILMINGTON, WILMINGTON.moved(0.0, 5.0)].map(on_diagram);
    assert_eq!(there, elsewhere + 1);
}

#[test]
fn a_cycle_of_charts_says_when_it_expires_and_when_it_has() {
    // The demonstration flies in the middle of January 2027.
    for (cycle, told) in [
        ("2612", "Expired 24-DEC-2026"),
        ("2613", "Expires 21-JAN-2027"),
    ] {
        let folder = Directory::new(&format!("shown-{cycle}"));
        let db = charts(&folder, cycle);
        let flier = flier(&db, WILMINGTON);
        let screen = Screen::at_startup((&flier.suite, &db));
        let words = screen.words(ALL);
        let row = words
            .iter()
            .position(|word| word.contains("Terminal Charts"));
        assert!(row.is_some() && words.contains(&told), "{words:?}");
    }
}
