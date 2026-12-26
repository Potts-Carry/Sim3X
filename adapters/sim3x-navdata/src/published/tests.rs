use sim3x_avionics::earth::LatLon;
use sim3x_avionics::navdata::{
    Airport, FuelKind, NavDb, NavPoint, NavaidKind, PointKind, RunwaySurface, StationClass,
    Traffic, Usage,
};

use super::codes;
use crate::Sim3xNavDb;
use crate::fixtures::{Waypoint, airport_directory, waypoint_pack};
use crate::left_out::LeftOut;
use crate::parts::Parts;

const WILMINGTON: LatLon = LatLon::new(39.6787, -75.6066);
const MILITARY: u32 = flightbag_core::waypoints::FLAG_APT_MILITARY;

/// Tables of one airport, of stations of which two share an identifier, and of three sites.
const TABLES: &str = r#"{
"places":[[["KILG","ILG"],39.6787,-75.6066,"MOGAS,A+,100LL,A",
  [["ASPH-TRTD",["1","N"],["19","Y"]],["ASPH",["09",""],["27","N"]]]],
 [["KDOV"],10.0,10.0,"100LL",[]]],
"stations":[["DQO","VORTAC",39.67814,-75.607086,"VL","","WILMINGTON"],
 ["IL","NDB",39.60,-75.60,"","MHW/LOM","NEWPORT"],
 ["IL","NDB",47.0,-96.8,"","MHW","FARGO"]],
"outlets":[["MIV","MILLVILLE","FSS",39.0,-75.0,[[121.5,""],[122.2,""]],null],
 ["MIV","DUPONT","FSS",39.678,-75.607,[[122.1,""]],["DQO",114.0]],
 ["ZNY","FLINT HILL","ARTCC",40.36,-75.35,[[123.825,"HIGH"],[124.625,"LOW"]],null]],
"channels":{"ILG":[["126.0","CTAF","","","","MALSR - CTAF"],
  ["126.0","LCL/P","WILMINGTON","","0630-2300",""],["123.95","ILG ASOS","","","",""],
  ["118.35","APCH/P DEP/P","PHILADELPHIA","","24",""]]},
"localizers":{"ILG":[["01","ILG","LS","I",110.3,13.1]]}}"#;

fn over(tables: Option<&str>) -> Sim3xNavDb {
    let waypoint = |ident, kind, name, at| Waypoint(ident, kind, "DE", name, at, 0, 0);
    let pack = [
        waypoint("DQO", 1, "Dupont (114 MHz)", [39.67814, -75.607086]),
        waypoint("IL", 5, "Hadin (248 kHz)", [39.60, -75.60]),
        waypoint("IL", 5, "Fargo (365 kHz)", [47.0, -96.8]),
        Waypoint(
            "KWRI",
            0,
            "NJ",
            "Mcguire",
            [40.0156, -74.5917],
            MILITARY,
            100,
        ),
    ];
    Sim3xNavDb::from_parts_that_read(Parts {
        waypoints: Some(waypoint_pack(&pack, None)),
        airport_directory: Some(airport_directory(&[], tables)),
        ..Parts::default()
    })
}

#[test]
fn what_the_avionics_have_no_room_for_is_counted_and_named() {
    assert_eq!(Sim3xNavDb::default().left_out, LeftOut::default());
    assert_eq!(over(Some(TABLES)).left_out, LeftOut::default());
    let long = "M".repeat(129);
    let tables = TABLES
        .replace("MILLVILLE", &long)
        .replace("ZNY", "ZNY NEW YORK CENTRE");
    let db = over(Some(&tables));
    let expected = LeftOut {
        points: vec!["ZNY NEW YORK CENTRE".to_owned()],
        names: vec![long.clone()],
    };
    assert_eq!(db.left_out, expected);
    let sites = |kind| db.nearest(kind, WILMINGTON, 9);
    assert!(sites(PointKind::Centre).is_empty());
    let cut = sites(PointKind::FlightService);
    let cut = cut.iter().find(|site| site.name.starts_with('M'));
    assert_eq!(cut.unwrap().name, &long[..128]);
}

/// Each end of the airport's runways with its traffic, and the surface of the runway.
fn runways(airport: &Airport) -> Vec<(&str, Option<Traffic>, RunwaySurface)> {
    let runways = airport.runways.iter();
    let ends = runways.flat_map(|runway| runway.ends.iter().map(move |end| (runway, end)));
    let mut ends: Vec<_> = ends
        .map(|(runway, end)| (end.ident.as_str(), end.traffic, runway.surface))
        .collect();
    ends.sort_unstable_by_key(|(ident, ..)| *ident);
    ends
}

#[test]
fn an_airport_has_the_fuel_the_traffic_and_the_ground_of_the_tables() {
    let db = over(Some(TABLES));
    let airport = db.airport("KILG").expect("an embedded airport");
    let fuels = [FuelKind::Avgas, FuelKind::Jet, FuelKind::Mogas];
    assert_eq!(
        (airport.fuel, airport.fuels.as_slice()),
        (Some(true), &fuels[..])
    );
    use RunwaySurface::{Hard, Sealed};
    let expected = [
        ("01", Some(Traffic::Left), Sealed),
        ("09", None, Hard),
        ("14", None, Hard),
        ("19", Some(Traffic::Right), Sealed),
        ("27", Some(Traffic::Left), Hard),
        ("32", None, Hard),
    ];
    assert_eq!(runways(&airport), expected);
    // The table's airport of this name lies elsewhere, so it is another one.
    assert!(
        db.airport("KDOV")
            .expect("an embedded airport")
            .fuels
            .is_empty()
    );
}

#[test]
fn an_airport_has_the_services_and_the_landing_aids_of_the_tables() {
    let airport = over(Some(TABLES)).airport("KILG").unwrap();
    let lines = airport.frequencies.iter();
    let lines: Vec<_> = lines
        .map(|f| (f.service.as_str(), f.khz, f.usable.mark(), f.part_time))
        .collect();
    let expected = [
        ("ASOS", 123_950, Some("RX"), false),
        ("Tower", 126_000, None, true),
        ("Approach", 118_350, None, false),
        ("Departure", 118_350, None, false),
        ("ILS 01", 110_300, None, false),
    ];
    assert_eq!(lines, expected);
    let tower = &airport.frequencies[1].notes;
    let told = [
        "Common traffic advisory frequency",
        "Remarks: MALSR - CTAF",
        "Call Sign: WILMINGTON",
        "Hours: 0630-2300",
    ];
    assert_eq!(tower[..], told);
    let zone = airport.time_zone.expect("a place in the United States");
    assert_eq!((zone.standard_min, zone.daylight), (-300, true));
}

#[test]
fn a_field_of_the_forces_is_a_military_one() {
    let db = over(None);
    let usage = |ident| db.airport(ident).expect("an embedded airport").usage;
    assert_eq!(
        (usage("KWRI"), usage("KILG")),
        (Usage::Military, Usage::Unknown)
    );
}

#[test]
fn a_station_has_the_city_and_the_class_of_the_one_that_stands_there() {
    let db = over(Some(TABLES));
    let known = |ident: &str, near| {
        let point = db.named(ident, near).remove(0);
        let known = db.station(&point).expect("a station of the tables");
        (known.city, known.class)
    };
    let fargo = LatLon::new(47.0, -96.8);
    assert_eq!(
        known("DQO", WILMINGTON),
        ("WILMINGTON".into(), Some(StationClass::Low))
    );
    assert_eq!(
        known("IL", WILMINGTON),
        ("NEWPORT".into(), Some(StationClass::Locator))
    );
    assert_eq!(
        known("IL", fargo),
        ("FARGO".into(), Some(StationClass::Medium))
    );
    // It is found by its city, and a chart marks the one at the marker apart.
    let found = db.searching("newp", true, WILMINGTON, 5);
    assert!(found.iter().any(|point| point.ident == "IL"));
    let around = |at: LatLon| [225.0, 45.0].map(|course| at.moved(course, 8.0));
    let kinds = |at| {
        let marks = db.navaid_marks(around(at), 9).into_iter();
        marks.map(|mark| mark.kind).collect::<Vec<_>>()
    };
    assert_eq!(kinds(WILMINGTON), [NavaidKind::Vortac, NavaidKind::Locator]);
    assert_eq!(kinds(fargo), [NavaidKind::Ndb]);
}

/// The transmitter on an airport of the Delaware valley, a few steps from the range of the
/// same identifier, and one of an identifier of its own.
#[test]
fn a_transmitter_for_tests_is_no_range_and_the_one_beside_it_stays() {
    const STATIONS: &str = r#"{"places":[],"outlets":[],"channels":{},"localizers":{},
"stations":[["TST","VOT",39.7004,-75.6,"","","TESTING"],
 ["TST","VOR/DME",39.7,-75.6,"H","","RANGE"],
 ["ONE","VOT",39.8,-75.6,"","","ALONE"]]}"#;
    let waypoint = |ident, kind, name, lat| Waypoint(ident, kind, "DE", name, [lat, -75.6], 0, 0);
    let ranges = |tables: Option<&str>| {
        let pack = [
            waypoint("TST", 3, "Testing (111 MHz)", 39.7004),
            waypoint("TST", 2, "Range (112.7 MHz)", 39.7),
            waypoint("ONE", 3, "Alone (109 MHz)", 39.8),
        ];
        let db = Sim3xNavDb::from_parts_that_read(Parts {
            waypoints: Some(waypoint_pack(&pack, None)),
            airport_directory: Some(airport_directory(&[], tables)),
            ..Parts::default()
        });
        let around = [225.0, 45.0].map(|course| WILMINGTON.moved(course, 20.0));
        let heard = db.nearest(PointKind::Vor, WILMINGTON, 9);
        let facts = heard.iter().map(|range| {
            let known = db.station(range).unwrap_or_default();
            (range.khz.expect("a frequency"), known.city, known.class)
        });
        let mut facts: Vec<_> = facts.collect();
        facts.sort_unstable_by_key(|(khz, ..)| *khz);
        (facts, db.navaid_marks(around, 9).len())
    };
    let high = Some(StationClass::High);
    assert_eq!(
        ranges(Some(STATIONS)),
        (vec![(112_700, "RANGE".to_owned(), high)], 1)
    );
    // Without the tables nothing tells them apart.
    let (all, marks) = ranges(None);
    assert_eq!((all.len(), marks), (3, 3));
}

#[test]
fn a_radio_site_has_the_frequency_to_call_and_the_range_it_answers_on() {
    let db = over(Some(TABLES));
    let near = |kind| db.nearest(kind, WILMINGTON, 9);
    let told = |point: &NavPoint| (point.name.to_string(), point.khz);
    let sites = near(PointKind::FlightService);
    let expected = [("DUPONT", 122_100), ("MILLVILLE", 122_200)];
    let expected = expected.map(|(name, khz)| (name.to_owned(), Some(khz)));
    assert_eq!(sites.iter().map(told).collect::<Vec<_>>(), expected);
    let voices = sites.iter().map(|site| {
        let voice = db.station(site).expect("a site of the tables").voice;
        voice.map(|voice| (voice.ident, voice.khz))
    });
    let expected = [Some(("DQO".to_owned(), 114_000)), None];
    assert_eq!(voices.collect::<Vec<_>>(), expected);
    let centre = &near(PointKind::Centre)[0];
    assert_eq!(told(centre), ("FLINT HILL".to_owned(), Some(124_625)));
}

#[test]
fn a_file_without_the_tables_adds_nothing() {
    let db = over(None);
    assert!(db.has_directory());
    let airport = db.airport("KILG").expect("an embedded airport");
    assert_eq!((airport.fuel, airport.fuels.len()), (None, 0));
    assert!(
        runways(&airport)
            .iter()
            .all(|(_, traffic, _)| traffic.is_none())
    );
    let station = db.named("DQO", WILMINGTON).remove(0);
    assert_eq!(db.station(&station), None);
    assert!(
        db.nearest(PointKind::FlightService, WILMINGTON, 9)
            .is_empty()
    );
}

#[test]
fn a_surface_of_several_parts_is_no_better_than_the_worst() {
    use RunwaySurface::{Dirt, Gravel, Hard, Sealed, Soft, Turf, Water};
    let known = [
        ("ASPH-CONC", Hard),
        ("PEM", Hard),
        ("TREATED", Sealed),
        ("CONC-TRTD", Sealed),
        ("GRAVEL", Gravel),
        ("SAND", Dirt),
        ("GRASS", Turf),
        ("WATER", Water),
        ("ASPH/GRVL", Soft),
        ("TURF-DIRT", Soft),
    ];
    for (code, surface) in known {
        assert_eq!(codes::surface(code), Some(surface), "{code}");
    }
    for code in ["", "MATS", "DECK", "TURF-MATS"] {
        assert_eq!(codes::surface(code), None, "{code}");
    }
}

#[test]
fn a_code_of_no_clear_meaning_says_nothing() {
    assert!(codes::fuels("").is_empty() && codes::fuels("NONE").is_empty());
    let class = codes::class;
    assert_eq!((class("", ""), class("", "TM")), (None, None));
    assert_eq!(class("VH", ""), Some(StationClass::High));
    assert_eq!(class("T", ""), Some(StationClass::Terminal));
    assert_eq!(class("", "LOMW"), Some(StationClass::Locator));
    assert_eq!(class("", "HW/DME"), Some(StationClass::Homing));
    assert_eq!(class("", "HHW"), Some(StationClass::Powerful));
}

/// The directories are listed in `SIM3X_NAVDATA_DIRS`, separated as in `PATH`.
#[test]
#[ignore = "needs a cycle of compiled navigation data; see SIM3X_NAVDATA_DIRS"]
fn a_real_cycle_tells_the_facts_of_the_country() {
    let list = std::env::var_os("SIM3X_NAVDATA_DIRS").expect("the directories to look in");
    let db = Sim3xNavDb::open(&std::env::split_paths(&list).collect::<Vec<_>>());
    let airport = |ident| db.airport(ident).expect("a known airport");
    assert_eq!(airport("KILG").fuels, [FuelKind::Avgas, FuelKind::Jet]);
    let usage = ["KNEL", "KDOV", "KILG"].map(|ident| airport(ident).usage);
    // The Air Force shares Dover with civil aircraft.
    assert_eq!(usage, [Usage::Military, Usage::Public, Usage::Public]);

    let everywhere = db.nearest(PointKind::Airport, WILMINGTON, 9_999);
    let fields: Vec<Airport> = everywhere
        .iter()
        .filter_map(|p| db.airport(&p.ident))
        .collect();
    let ends = || fields.iter().flat_map(|field| runways(field));
    let count = |wanted: &dyn Fn(Option<Traffic>, RunwaySurface) -> bool| {
        ends()
            .filter(|(_, traffic, surface)| wanted(*traffic, *surface))
            .count()
    };
    let turns = |way| count(&|traffic, _| traffic == Some(way));
    assert!(turns(Traffic::Left) > 6_000 && turns(Traffic::Right) > 1_000);
    use RunwaySurface::{Dirt, Gravel, Hard, Sealed, Soft, Turf, Water};
    for word in [Hard, Turf, Gravel, Dirt, Soft, Water, Sealed] {
        assert!(count(&|_, surface| surface == word) > 0, "{}", word.word());
    }

    // The chart marks as serviced every airport whose page sells fuel.
    let corners = [LatLon::new(17.0, -170.0), LatLon::new(72.0, -60.0)];
    let marks = db.airport_marks(corners, 99_999);
    let sold = |ident: &str| {
        db.airport(ident)
            .is_some_and(|field| field.fuel == Some(true))
    };
    assert!(marks.len() > 10_000);
    assert!(
        !marks
            .iter()
            .any(|mark| !mark.serviced && sold(&mark.point.ident))
    );

    // The bearing windows find a range by what the receiver hears of it.
    for (ident, khz) in [("DQO", 114_000), ("ACY", 117_150), ("HGR", 109_800)] {
        let mut called = db.named(ident, WILMINGTON).into_iter();
        let heard = |point: &NavPoint| point.kind == PointKind::Vor && point.khz == Some(khz);
        assert!(called.any(|point| heard(&point)), "{ident}");
    }

    let station = db.named("DQO", WILMINGTON).remove(0);
    let known = db.station(&station).expect("a station of the tables");
    assert_eq!(
        (known.city.as_str(), known.class),
        ("WILMINGTON", Some(StationClass::Low))
    );
    for kind in [PointKind::Vor, PointKind::Ndb] {
        let all = db.nearest(kind, WILMINGTON, 9_999);
        let facts: Vec<_> = all.iter().filter_map(|point| db.station(point)).collect();
        let classed = facts.iter().filter(|known| known.class.is_some()).count();
        assert!(facts.len() * 100 > all.len() * 95 && classed * 100 > all.len() * 85);
    }
    let sites = db.nearest(PointKind::FlightService, WILMINGTON, 9_999);
    let voices = sites
        .iter()
        .filter_map(|site| db.station(site)?.voice)
        .count();
    assert!(sites.len() > 400 && voices > 10);
    assert!(db.nearest(PointKind::Centre, WILMINGTON, 9_999).len() > 700);
}

/// Each of these ranges has a transmitter for tests of its own name on the same airport.
#[test]
#[ignore = "needs a cycle of compiled navigation data; see SIM3X_NAVDATA_DIRS"]
fn a_real_cycle_offers_the_ranges_without_the_transmitters_for_tests() {
    let list = std::env::var_os("SIM3X_NAVDATA_DIRS").expect("the directories to look in");
    let db = Sim3xNavDb::open(&std::env::split_paths(&list).collect::<Vec<_>>());
    for (ident, khz) in [("BOS", 112_700), ("SFO", 115_800), ("PVD", 115_600)] {
        let called = db.named(ident, WILMINGTON).into_iter();
        let ranges = called.filter(|point| point.kind == PointKind::Vor);
        let ranges: Vec<_> = ranges
            .map(|range| {
                let class = db.station(&range).and_then(|known| known.class);
                (range.khz, class.is_some())
            })
            .collect();
        assert_eq!(ranges, [(Some(khz), true)], "{ident}");
    }
}

/// The cycle that the directories hold begins on 24 December 2026; the program has the one
/// before it.
#[test]
#[ignore = "needs cycle 2613 of compiled navigation data; see SIM3X_NAVDATA_DIRS"]
fn a_real_cycle_is_flown_with_from_its_first_day() {
    let list = std::env::var_os("SIM3X_NAVDATA_DIRS").expect("the directories to look in");
    let directories: Vec<_> = std::env::split_paths(&list).collect();
    for (day, utc_s, cycle) in [
        ("23-DEC-2026", 1_798_027_200, "2612"),
        ("20-JAN-2027", 1_800_446_400, "2613"),
    ] {
        let parts = crate::Parts::find_on(&directories, utc_s);
        let airports = crate::editions::of_airports(&parts.airports).expect("an edition");
        assert_eq!(airports.cycle, cycle, "on {day}");
    }
}
