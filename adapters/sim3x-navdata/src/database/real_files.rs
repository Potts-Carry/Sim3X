//! The database over a whole cycle of real data, which is too large to keep with the
//! sources. The directories are listed in `SIM3X_NAVDATA_DIRS`, separated as in `PATH`; by
//! default the packs are looked for where the tablet's build leaves them.

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use sim3x_avionics::Suite;
use sim3x_avionics::demo::Flier;
use sim3x_avionics::earth::LatLon;
use sim3x_avionics::navdata::{
    AirportCriteria, AirportMark, AirspaceClass, AirwayLevel, ApproachGuidance, FixRole, NavDb,
    NavPoint, NavaidKind, PointKind, ProcedureKind, ProcedureLeg, Site, Surface, WantedSurface,
};

use super::Sim3xNavDb;
use crate::Parts;

mod places;

const WILMINGTON: LatLon = LatLon::new(39.6787, -75.6066);
const DALLAS: LatLon = LatLon::new(32.897, -97.038);
const PHILADELPHIA: LatLon = LatLon::new(39.8721, -75.2407);

fn directories() -> Vec<PathBuf> {
    // Fails when a subscriber is set, which then shows the log just as well.
    tracing_subscriber::fmt().with_test_writer().try_init().ok();
    std::env::var_os("SIM3X_NAVDATA_DIRS").map_or_else(
        || {
            vec![
                concat!(
                    env!("CARGO_MANIFEST_DIR"),
                    "/../../target/ipad-bundle-resources"
                )
                .into(),
            ]
        },
        |list| std::env::split_paths(&list).collect(),
    )
}

fn open() -> Sim3xNavDb {
    let directories = directories();
    let start = Instant::now();
    let db = Sim3xNavDb::open(&directories);
    tracing::info!("load: {:.1?}", start.elapsed());
    db
}

fn check_airports(db: &Sim3xNavDb) {
    for ident in ["KILG", "KDOV", "KPHL"] {
        let airport = db.airport(ident).expect("a Delaware valley airport");
        let services: Vec<String> = airport
            .frequencies
            .iter()
            .map(|f| format!("{} {:.3}", f.service, f64::from(f.khz) / 1e3))
            .collect();
        tracing::info!("{ident} {}: {}", airport.point.name, services.join(", "));
        assert!(airport.point.towered && !airport.runways.is_empty());
        assert!(services.iter().any(|service| service.starts_with("Tower")));
        let offers = |word: &str| services.iter().any(|service| service.starts_with(word));
        assert!(offers("ILS") && (offers("ASOS") || offers("AWOS") || ident == "KDOV"));
    }
}

fn check_approaches(db: &Sim3xNavDb) {
    let heads = db.procedures("KILG");
    for head in &heads {
        tracing::info!(
            "KILG {} {:?} from {:?}",
            head.title,
            head.guidance,
            head.transitions
        );
    }
    let ils = heads.iter().filter(|h| h.guidance == ApproachGuidance::Ils);
    let rnav = heads.iter().filter(|h| h.title.starts_with("RNAV"));
    assert!(ils.clone().count() >= 1 && rnav.clone().count() >= 2);
    for head in ils.chain(rnav) {
        let ways_in = head.transitions.iter().map(|name| Some(name.as_str()));
        for transition in ways_in.chain([None]) {
            let fixes = db.procedure("KILG", &head.key, transition);
            let line: Vec<String> = fixes
                .iter()
                .map(|ProcedureLeg { leg, .. }| {
                    let ident = leg.fix().map_or("", |fix| &fix.ident);
                    format!("{ident} {:?} {:?}", leg.role, leg.altitude)
                })
                .collect();
            tracing::info!("KILG {} {transition:?}: {}", head.title, line.join("; "));
            let count = |role| fixes.iter().filter(|fix| fix.leg.role == role).count();
            assert_eq!(count(FixRole::Final), 1);
            assert_eq!(count(FixRole::MissedApproachPoint), 1);
            assert!(count(FixRole::Missed) >= 1);
            if let Some(name) = transition {
                assert_eq!(fixes[0].leg.fix().unwrap().ident, name);
                assert!(count(FixRole::Initial) >= 1);
            }
        }
    }
}

fn check_airway(db: &Sim3xNavDb) {
    let idents = |from, to| -> Vec<String> {
        let points = db.airway("V16", from, to);
        points.into_iter().map(|point| point.ident).collect()
    };
    let out = idents("ENO", "CYN");
    tracing::info!("V16: {}", out.join(" "));
    assert!(out.len() > 2 && out.contains(&"VCN".to_owned()));
    let back: Vec<String> = idents("CYN", "ENO").into_iter().rev().collect();
    assert_eq!(out, back);
    assert!(db.airway_through("V16", "VCN").len() >= out.len());
}

fn check_airspace(db: &Sim3xNavDb) {
    let near = db.airspaces(PHILADELPHIA, 20.0);
    let shelves: Vec<_> = near
        .iter()
        .filter(|a| a.class == AirspaceClass::B)
        .collect();
    for shelf in &shelves {
        let (floor, ceiling) = (shelf.floor_ft, shelf.ceiling_ft);
        tracing::info!(
            "{}: {floor} to {ceiling} ft, {} corners",
            shelf.name,
            shelf.outline.len()
        );
        assert!(floor < ceiling && ceiling == 7_000.0);
    }
    assert!(shelves.len() >= 5);
    assert_eq!(shelves[0].floor_ft, 0.0, "the airport is under the core");
    let around = db.airspaces(WILMINGTON, 1.0);
    let field = around.iter().find(|a| a.class == AirspaceClass::D);
    let tuned = db.airspace_frequencies(field.expect("the tower's airspace"));
    tracing::info!("around Wilmington: {tuned:?}");
    assert!(tuned.iter().any(|f| f.service == "WILMINGTON Tower"));
    let around = db.airspaces(PHILADELPHIA, 100.0);
    let classes = [
        AirspaceClass::E,
        AirspaceClass::ModeCVeil,
        AirspaceClass::RadarService,
        AirspaceClass::Identification,
        AirspaceClass::Other,
    ];
    for class in classes {
        let known = around.iter().filter(|a| a.class == class);
        let known: BTreeSet<_> = known.map(|a| a.name.as_str()).collect();
        tracing::info!("{class:?} around Philadelphia: {known:?}");
        assert!(!known.is_empty(), "{class:?}");
    }
}

fn check_marks(db: &Sim3xNavDb) {
    let corners = [225.0, 45.0].map(|course| WILMINGTON.moved(course, 60.0));
    let marks = db.airport_marks(corners, 2_000);
    let count = |is: fn(&AirportMark) -> bool| marks.iter().filter(|mark| is(mark)).count();
    let kinds = [
        ("heliports", count(|m| m.site == Site::Heliport)),
        ("private", count(|m| m.usage.is_restricted())),
        ("public", count(|m| !m.usage.is_restricted())),
        ("serviced", count(|m| m.serviced)),
        ("hard", count(|m| m.surface == Surface::Hard)),
        ("soft", count(|m| m.surface == Surface::Soft)),
        ("with an approach", count(|m| m.instrument)),
    ];
    tracing::info!(?kinds, "airports within 42 nm");
    assert!(kinds.iter().all(|(_, count)| *count > 5), "{kinds:?}");

    let navaids = db.navaid_marks(corners, 99);
    let dupont = navaids.iter().find(|mark| mark.point.ident == "DQO");
    assert_eq!(dupont.map(|mark| mark.kind), Some(NavaidKind::Vortac));

    let legs = db.airway_legs(WILMINGTON, 60.0, AirwayLevel::Low, 400);
    let known = legs.iter().filter(|leg| leg.minimum_ft.is_some()).count();
    tracing::info!(
        legs = legs.len(),
        known,
        "low airway legs with a minimum altitude"
    );
    let minimums = legs.iter().filter_map(|leg| leg.minimum_ft);
    assert!(minimums.clone().count() > 5);
    assert!(minimums.clone().all(|ft| (1_000.0..18_000.0).contains(&ft)));
}

fn time(what: &str, ask: impl Fn() -> usize) {
    const TIMES: u32 = 50;
    let start = Instant::now();
    let found = (0..TIMES).map(|_| ask()).max().unwrap_or_default();
    tracing::info!("{what}: {:.1?} for {found}", start.elapsed() / TIMES);
}

fn measure(db: &Sim3xNavDb) {
    let kinds = [
        PointKind::Airport,
        PointKind::Vor,
        PointKind::Ndb,
        PointKind::Fix,
        PointKind::VisualPoint,
    ];
    let box_of = |reach| [225.0, 45.0].map(|course| WILMINGTON.moved(course, reach));
    let (small, large) = (box_of(141.4), box_of(530.0));
    time("within 200 nm box", || db.within(small, &kinds, 300).len());
    time("within 750 nm box", || db.within(large, &kinds, 300).len());
    time("nearest airport", || {
        db.nearest(PointKind::Airport, WILMINGTON, 1).len()
    });
    time("nearest 25 airports", || {
        db.nearest(PointKind::Airport, WILMINGTON, 25).len()
    });
    let long = AirportCriteria {
        surface: WantedSurface::HardOnly,
        runway_ft: 8_000.0,
        ..AirportCriteria::default()
    };
    let ocean = LatLon::new(33.0, -45.0);
    for (what, at) in [("Dallas", DALLAS), ("the ocean", ocean)] {
        time(&format!("nearest hard 8,000 ft, {what}"), || {
            db.nearest_airports(at, &long, 15).len()
        });
        time(&format!("every hard 8,000 ft, {what}"), || {
            db.nearest_airports(at, &long, usize::MAX).len()
        });
    }
    time("airspaces within 30 nm", || {
        db.airspaces(WILMINGTON, 30.0).len()
    });
    time("airspaces within 200 nm", || {
        db.airspaces(WILMINGTON, 200.0).len()
    });
    time("airway legs within 200 nm", || {
        db.airway_legs(WILMINGTON, 200.0, AirwayLevel::Low, 400)
            .len()
    });
    time("airports of a map 100 nm wide", || {
        db.airport_marks(box_of(127.0), 90).len()
    });
    time("name search", || {
        db.searching("new", false, WILMINGTON, 20).len()
    });
    time("procedures of Denver", || db.procedures("KDEN").len());
    time("variation", || {
        usize::from(db.variation_deg(WILMINGTON) < 0.0)
    });
}

#[test]
#[ignore = "needs a cycle of compiled navigation data; see SIM3X_NAVDATA_DIRS"]
fn a_real_cycle_has_the_delaware_valley() {
    let db = open();
    for edition in db.editions() {
        tracing::info!("{edition:?}");
    }
    check_airports(&db);
    check_approaches(&db);
    check_airway(&db);
    check_airspace(&db);
    check_marks(&db);
    measure(&db);
}

/// Works a glide out over real airports and obstacles, and says how long the step takes in
/// which the avionics look around.
#[test]
#[ignore = "needs a cycle of compiled navigation data; see SIM3X_NAVDATA_DIRS"]
fn a_glide_over_a_real_city_ends_on_a_long_runway() {
    let asked = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&asked);
    let ground = move |_: LatLon| {
        counted.fetch_add(1, Ordering::Relaxed);
        Some(500.0)
    };
    let db = Sim3xNavDb::from_parts_that_read(Parts::find(&directories()).with_terrain(ground));
    let mut flier = Flier::touring();
    flier.fly(1.0);
    let los_angeles = LatLon::new(33.95, -118.2);
    for (what, at) in [("Dallas", DALLAS), ("Los Angeles", los_angeles)] {
        let mut sensed = flier.suite.sensed.clone();
        let fix = sensed.gps.as_mut().expect("a position");
        (fix.at, fix.altitude_ft) = (at, 12_000.0);
        let mut suite = Suite::new(flier.suite.aircraft.clone());
        let mut step = || {
            let (before, start) = (asked.load(Ordering::Relaxed), Instant::now());
            suite.step(sensed.clone(), 0.05, &db);
            (start.elapsed(), asked.load(Ordering::Relaxed) - before)
        };
        let (looked, heights) = step();
        let (between, _) = step();
        let glide = &suite.glide;
        let reach = glide.ring.iter().map(|end| end.distance_nm(at));
        let near = db.airports_within(at, reach.fold(0.0, f64::max));
        let best = glide.best.as_ref().map(|best| best.ident.as_str());
        tracing::info!(best, runway = ?glide.runway, near = near.len(), heights, "{what}");
        tracing::info!("{what}: {looked:.1?} with a look around, {between:.1?} without");
        let runway = glide.runway.as_ref().expect("a runway in reach");
        assert!(
            runway.hard == Some(true) && runway.length_ft > 10_000.0,
            "{runway:?}"
        );
    }
}

/// Looks for the best airport of a glide at places half a degree apart over the lower 48
/// states, from as high as takes the aircraft 17 miles and once around.
#[test]
#[ignore = "needs a cycle of compiled navigation data; see SIM3X_NAVDATA_DIRS"]
fn fields_that_are_not_surveyed_help_where_there_is_no_other() {
    const REACH_NM: f64 = 17.0;
    let parts = Parts::find(&directories()).with_terrain(|_: LatLon| Some(0.0));
    // The real ones stand on real hills, far above this flat ground.
    let parts = Parts {
        obstacles: None,
        ..parts
    };
    let db = Sim3xNavDb::from_parts_that_read(parts);
    let mut flier = Flier::touring();
    flier.fly(1.0);
    let (mut without, mut fields, mut helped, mut hard) = (0, 0, 0, 0);
    for (south, west) in (0..46).flat_map(|south| (0..110).map(move |west| (south, west))) {
        let at = LatLon::new(
            26.0 + f64::from(south) * 0.5,
            -124.0 + f64::from(west) * 0.5,
        );
        let surveyed = db.airports_within(at, REACH_NM);
        let near = db.landings_within(at, REACH_NM);
        // One that lies high may be out of reach.
        let low = |field: &NavPoint| field.elevation_ft.is_some_and(|ft| ft < 500.0);
        let long = |field: &NavPoint| {
            field.elevation_ft.is_none() && field.longest_runway_ft.is_some_and(|ft| ft >= 1_500.0)
        };
        if surveyed.is_empty() {
            without += usize::from(!db.landings_within(at, 60.0).is_empty());
            fields += usize::from(near.iter().any(long));
        }
        let mut sensed = flier.suite.sensed.clone();
        let fix = sensed.gps.as_mut().expect("a position");
        (fix.at, fix.altitude_ft) = (at, 13_000.0);
        let mut suite = Suite::new(flier.suite.aircraft.clone());
        suite.step(sensed, 0.05, &db);
        let Some(best) = &suite.glide.best else {
            assert!(!near.iter().any(long), "nothing at {at:?}");
            continue;
        };
        let known = db.airport(&best.ident).expect("the airport");
        let known = !known.runways.is_empty();
        let passed = surveyed.iter().any(low) && !known;
        assert!(!passed, "{} at {at:?}", best.ident);
        let runway = suite.glide.runway.as_ref().expect("a runway");
        helped += usize::from(!known);
        hard += usize::from(!known && runway.hard == Some(true));
    }
    tracing::info!(
        without,
        fields,
        helped,
        hard,
        "fields that are not surveyed"
    );
    assert!(helped >= fields && fields > 100);
}

#[test]
#[ignore = "needs a cycle of compiled navigation data; see SIM3X_NAVDATA_DIRS"]
fn every_procedure_of_a_real_cycle_can_be_flown() {
    let db = open();
    let (mut procedures, mut transitions, mut broken) = (0, 0, Vec::new());
    for airport in db.airports.records() {
        let ident = airport.ids.primary.to_string();
        let heads = db.procedures(&ident);
        let keys: BTreeSet<&str> = heads.iter().map(|head| head.key.as_str()).collect();
        assert_eq!(keys.len(), heads.len(), "{ident}: keys are unique");
        procedures += heads.len();
        for head in &heads {
            let ways_in = head.transitions.iter().map(|name| Some(name.as_str()));
            transitions += ways_in.len();
            for transition in ways_in.chain([None]) {
                let fixes = db.procedure(&ident, &head.key, transition);
                // A procedure whose fixes are all in its transitions needs one chosen.
                let is_flown = match (head.kind, transition) {
                    (ProcedureKind::Approach, _) => is_whole_approach(&fixes),
                    (_, Some(_)) => !fixes.is_empty(),
                    (_, None) => !fixes.is_empty() || !head.transitions.is_empty(),
                };
                if !is_flown {
                    broken.push(format!("{ident} {} {transition:?}", head.title));
                }
            }
        }
    }
    tracing::info!(procedures, transitions, ?broken, "procedures");
    assert!(procedures > 10_000);
    assert!(broken.is_empty());
}

/// The fixes of a procedure, once where legs behind each other end at one.
fn points(legs: &[ProcedureLeg]) -> Vec<NavPoint> {
    let mut points: Vec<_> = legs.iter().filter_map(|to| to.point.clone()).collect();
    points.dedup_by(|b, a| a.ident == b.ident);
    points
}

/// Gives the fixes of the pack the places of the `published` ones, and counts those that are
/// another place of the same name. The pack has a station where its distance equipment is,
/// which can be some hundred feet beside it.
fn put_right(pack: &mut [NavPoint], published: &[NavPoint], airport: LatLon) -> u32 {
    let mut elsewhere = 0_u32;
    for point in pack {
        let Some(fix) = published.iter().find(|fix| fix.ident == point.ident) else {
            continue;
        };
        let apart_nm = fix.at.distance_nm(point.at);
        if apart_nm < 0.1 {
            point.at = fix.at;
        } else if apart_nm > 100.0 {
            // No two fixes of one procedure lie so far apart.
            assert!(airport.distance_nm(fix.at) < airport.distance_nm(point.at));
            tracing::info!("the pack has {} at {:?}", point.ident, point.at);
            *point = fix.clone();
            elsewhere = elsewhere.wrapping_add(1);
        }
    }
    elsewhere
}

fn names(points: &[NavPoint]) -> String {
    let named = points.iter().map(|point| point.ident.as_str());
    named.collect::<Vec<_>>().join(" ")
}

#[test]
#[ignore = "needs a cycle of compiled navigation data; see SIM3X_NAVDATA_DIRS"]
fn the_published_legs_go_by_the_fixes_of_the_pack() {
    let db = open();
    let (mut ways, mut unreadable, mut others) = (0_u32, 0_u32, 0_u32);
    let mut elsewhere = 0_u32;
    for airport in db.airports.records() {
        let ident = airport.ids.primary.to_string();
        let heads = db.procedures(&ident);
        let Some(at) = db.airport(&ident).map(|airport| airport.point.at) else {
            assert!(heads.is_empty(), "{ident}");
            continue;
        };
        for head in &heads {
            let ways_in = head.transitions.iter().map(|name| Some(name.as_str()));
            for transition in ways_in.chain([None]) {
                ways = ways.wrapping_add(1);
                let name = format!("{ident} {} {transition:?}", head.key);
                let legs = match db.legs(&ident, &head.key, transition) {
                    Ok(legs) => legs,
                    Err(error) => {
                        tracing::info!("{name}: {error}");
                        unreadable = unreadable.wrapping_add(1);
                        continue;
                    }
                };
                let is_whole = head.kind != ProcedureKind::Approach || is_whole_approach(&legs);
                assert!(is_whole, "{name}");
                assert_eq!(db.procedure(&ident, &head.key, transition), legs, "{name}");
                let row = db.row_of_fixes(&ident, &head.key, transition);
                let (mut fixes, legs) = (points(&row), points(&legs));
                let misplaced = put_right(&mut fixes, &legs, at);
                elsewhere = elsewhere.wrapping_add(misplaced);
                if fixes != legs {
                    tracing::info!("{name}: {} {}", names(&fixes), names(&legs));
                    others = others.wrapping_add(1);
                    // A way in that turns back leaves out what it does not come by.
                    fixes.retain(|fix| legs.contains(fix));
                    assert_eq!(fixes, legs, "{name}");
                }
            }
        }
    }
    tracing::info!(ways, unreadable, others, elsewhere, "legs");
    assert!(ways > 30_000);
    assert!(unreadable * 5_000 < ways && others * 500 < ways && elsewhere * 5_000 < ways);
}

/// Whether `fixes` come to one final fix, then to one missed approach point, and have
/// nothing but the missed approach after it.
fn is_whole_approach(fixes: &[ProcedureLeg]) -> bool {
    let places = |role| {
        let numbered = fixes.iter().enumerate();
        let of_role = numbered.filter(move |(_, fix)| fix.leg.role == role);
        of_role.map(|(place, _)| place).collect::<Vec<_>>()
    };
    let (finals, points) = (places(FixRole::Final), places(FixRole::MissedApproachPoint));
    let missed = places(FixRole::Missed);
    let after = |point: usize| (point + 1..fixes.len()).eq(missed.iter().copied());
    matches!((&finals[..], &points[..]), ([last], [point]) if last < point && after(*point))
}
