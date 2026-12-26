//! Waypoints: finding one, what is known of it, and those the pilot stores.

use sim_glass::Theme;

use super::crew::Crew;
use super::fitted::alone::alone;
use super::ink::Ink;
use crate::unit::Key;
use crate::unit::act::waypoint_tab::{FREQUENCIES, RUNWAYS};
use crate::unit::act::{Act, Entry, Page, PointFor, PointWindow, Popup, Tabs};
use crate::unit::fields::to_magnetic;
use crate::unit::popup::{area, choose_radio};
use crate::unit::position::written;
use crate::unit::style::{compass, distance};
use sim3x_avionics::demo::{called, point};
use sim3x_avionics::earth::{FEET_PER_NM, LatLon, wrap_180};
use sim3x_avionics::navdata::{
    NavDb, PointKind, ProcedureKind, RunwayLights, RunwaySurface, Usage,
};

/// Types an identifier on the waypoint page.
pub(super) fn look_up(crew: &mut Crew, ident: &str) {
    crew.unit.state.show(Page::Waypoint);
    crew.look();
    crew.tap(&Act::Enter(Entry::Point(PointFor::Look)));
    crew.enter(ident);
}

#[test]
fn the_pilot_says_which_of_two_waypoints_of_a_name_is_meant() {
    let mut crew = Crew::aboard();
    let mut other = point("TSV", PointKind::Ndb, 20.0, 80.0);
    other.khz = Some(365);
    crew.flier.world.more.push(other);
    look_up(&mut crew, "TSV");
    assert!(
        matches!(crew.top(), Some(Popup::Point(PointWindow::Found(found))) if found.points.len() == 2)
    );
    assert_eq!(crew.lettered("Duplicates Found"), 1);
    crew.tap_on(|act| matches!(act, Act::Take(PointFor::Look, p) if p.kind == PointKind::Ndb));
    let shown = crew.unit.state.subject(&crew.flier.suite).unwrap();
    assert_eq!((shown.kind, crew.top()), (PointKind::Ndb, None));
}

#[test]
fn a_beacon_is_tuned_in_kilohertz() {
    let mut crew = Crew::aboard();
    look_up(&mut crew, "FD");
    assert_eq!(crew.lettered("341 KHZ"), 1);
    assert_eq!(crew.lettered("MHZ"), 0);
    look_up(&mut crew, "ELM");
    assert_eq!(crew.lettered("116.20 MHZ"), 1);
}

#[test]
fn the_display_chooses_again_once_it_would_choose_what_the_pilot_did() {
    let mut crew = Crew::aboard();
    let ident = |crew: &Crew| {
        let shown = crew.unit.state.subject(&crew.flier.suite).unwrap();
        shown.ident
    };
    look_up(&mut crew, "KIVY");
    crew.pass(5.0);
    assert_eq!(ident(&crew), "KIVY");
    look_up(&mut crew, "KTST");
    let clear = sim3x_avionics::suite::fms::PlanCommand::Clear;
    crew.flier.send(sim3x_avionics::Command::Plan(clear));
    crew.pass(5.0);
    // With no plan the display chooses the nearest airport.
    let nearest = crew.flier.suite.nearest_airport.clone().unwrap().ident;
    assert_ne!(nearest, "KTST");
    assert_eq!(ident(&crew), nearest);
}

#[test]
fn the_lights_of_a_runway_are_tuned_with_a_touch() {
    let mut crew = Crew::aboard();
    look_up(&mut crew, "KABL");
    crew.tap(&Act::Tab(Tabs::Waypoint, RUNWAYS));
    assert_eq!(crew.lettered("Hard Surface"), 1);
    crew.tap(&Act::Open(choose_radio("KABL Lights", 122_800)));
    let first = |act: &Act| {
        use sim3x_avionics::command::{Command, RadioCommand, TunerId};
        matches!(
            act,
            Act::SendClose(Command::Radio(RadioCommand::Standby(TunerId::Com(0), _)))
        )
    };
    crew.tap_on(first);
    assert_eq!(crew.flier.suite.radios.com[0].standby_khz, 122_800);
    // Those of a long runway burn all night, and a strip of grass has none.
    look_up(&mut crew, "KCOL");
    crew.tap(&Act::Tab(Tabs::Waypoint, RUNWAYS));
    assert_eq!(
        (
            crew.lettered("Lights Freq"),
            crew.lettered("Full Time Lights")
        ),
        (0, 1)
    );
    look_up(&mut crew, "KHAL");
    crew.tap(&Act::Tab(Tabs::Waypoint, RUNWAYS));
    assert_eq!(
        (crew.lettered("Turf Surface"), crew.lettered("No Lights")),
        (1, 1)
    );
}

#[test]
fn more_is_told_of_a_frequency_where_more_is_known() {
    let mut crew = Crew::aboard();
    look_up(&mut crew, "KCOL");
    crew.tap(&Act::Tab(Tabs::Waypoint, FREQUENCIES));
    assert_eq!(
        (crew.lettered("Tower  PT  *"), crew.lettered("ATIS  RX")),
        (1, 1)
    );
    crew.tap_on(|act| matches!(act, Act::Open(Popup::Point(PointWindow::Frequency(..)))));
    assert_eq!(crew.lettered("0600-2200"), 1);
}

#[test]
fn the_radial_of_a_station_is_the_one_the_aircraft_is_on() {
    let mut crew = Crew::aboard();
    crew.flier.at = sim3x_avionics::demo::FIELD
        .moved(180.0, 10.0)
        .moved(90.0, 6.0);
    crew.pass(0.2);
    look_up(&mut crew, "TSV");
    // East of the station by true north, where the variation is eleven degrees west.
    assert_eq!(crew.lettered("Radial 101°M"), 1);
}

#[test]
fn the_wind_is_told_along_and_across_each_end_with_its_gusts() {
    let mut crew = Crew::aboard();
    crew.pass(1.0);
    look_up(&mut crew, "KABL");
    crew.tap(&Act::Tab(Tabs::Waypoint, RUNWAYS));
    let weather = crew.flier.suite.sensed.weather.as_mut().unwrap();
    let report = weather.metars.iter_mut().find(|m| m.ident == "KABL");
    let report = report.unwrap();
    report.gust_kt = Some(21.0);
    let (from, kt) = (report.wind_deg.unwrap(), report.wind_kt);
    crew.look();
    let runway = crew.flier.world.airport("KABL").unwrap().runways.remove(0);
    let off = wrap_180(from - runway.ends[0].course_deg).to_radians();
    // The two ends have the same parts of the wind, from opposite sides.
    for share in [off.cos().abs(), off.sin().abs()] {
        let part = format!("{:.0}G{:.0}", kt * share, 21.0 * share);
        assert_eq!(crew.lettered(&part), 2, "{part}");
    }
}

#[test]
fn what_the_database_does_not_know_is_not_made_up() {
    let mut crew = Crew::aboard();
    crew.flier.world.published = false;
    for (ident, unknown) in [
        ("KABL", "Fuel Available"),
        ("KABL", "UTC ____"),
        ("ELM", "Class ____"),
        ("FD", "Type ____"),
    ] {
        look_up(&mut crew, ident);
        assert_eq!(crew.lettered(unknown), 1, "{ident}");
    }
    look_up(&mut crew, "KABL");
    crew.tap(&Act::Tab(Tabs::Waypoint, RUNWAYS));
    assert_eq!(crew.lettered("____ Traffic"), 1);
}

#[test]
fn an_airport_tells_the_kinds_of_its_fuel() {
    let mut crew = Crew::aboard();
    for (ident, fuel) in [
        ("KTST", "Avgas, Jet Fuel"),
        ("KABL", "Avgas"),
        ("KBRK", "No Fuel"),
    ] {
        look_up(&mut crew, ident);
        assert_eq!(crew.lettered(fuel), 1, "{ident}");
        // Five hours behind, and four while the clocks are put forward.
        assert_eq!(crew.lettered("UTC-5 (-4 DST)"), 1);
    }
}

#[test]
fn a_station_tells_its_city_and_its_class() {
    let mut crew = Crew::aboard();
    let mut locator = point("TS", PointKind::Ndb, 270.0, 4.5);
    locator.khz = Some(365);
    crew.flier.world.more.push(locator);
    for (ident, class, city) in [
        ("TSV", "Class High", "TEST TOWN XX"),
        ("COL", "Class Low", "COLEMAN XX"),
        ("ELM", "Class Terminal", "ELMWOOD XX"),
        ("FD", "Type MH", "FORDHAM XX"),
        ("TS", "Type LOM", "TEST TOWN XX"),
    ] {
        look_up(&mut crew, ident);
        assert_eq!(
            (crew.lettered(class), crew.lettered(city)),
            (1, 1),
            "{ident}"
        );
    }
}

/// The runway tab of an airport.
fn runway_tab(crew: &mut Crew, ident: &str) {
    look_up(crew, ident);
    crew.tap(&Act::Tab(Tabs::Waypoint, RUNWAYS));
}

#[test]
fn one_runway_of_several_is_chosen_and_each_end_has_its_traffic() {
    let mut crew = Crew::aboard();
    runway_tab(&mut crew, "KCOL");
    let shown = |crew: &Crew| {
        ["Runway 04-22", "9500 x 75", "5100 x 75", "Left Traffic"].map(|text| crew.lettered(text))
    };
    assert_eq!(shown(&crew), [1, 1, 0, 1]);
    crew.tap_on(|act| matches!(act, Act::Open(Popup::Choices(c)) if c.title == "Runway"));
    let other =
        |act: &Act| matches!(act, Act::All(acts) if acts.contains(&Act::Tab(Tabs::Runway, 1)));
    crew.tap_on(other);
    assert_eq!(crew.top(), None);
    assert_eq!(shown(&crew), [0, 0, 1, 0]);
    assert_eq!(crew.lettered("Runway 13-31"), 1);
    assert_eq!(crew.lettered("13 Left, 31 Right Traffic"), 1);
    // Another airport starts with its longest runway again.
    let mut other = crew.flier.world.airport("KCOL").unwrap();
    other.point.ident = called("KTWO");
    crew.flier.world.fields.push(other);
    look_up(&mut crew, "KTWO");
    assert_eq!(shown(&crew), [1, 1, 0, 1]);
}

#[test]
fn the_ground_and_the_lights_of_a_runway_have_the_words_of_the_guide() {
    use RunwaySurface::{Dirt, Gravel, Sealed, Soft, Unknown, Water};
    let mut crew = Crew::aboard();
    runway_tab(&mut crew, "KABL");
    let mut field = crew.flier.world.airport("KABL").unwrap();
    field.usage = Usage::Military;
    for (surface, lights, words) in [
        (
            Gravel,
            RunwayLights::PartTime,
            ["Gravel Surface", "Part Time Lights"],
        ),
        (Dirt, RunwayLights::None, ["Dirt Surface", "No Lights"]),
        (
            Soft,
            RunwayLights::Unknown,
            ["Soft Surface", "Lights Unknown"],
        ),
        (Water, RunwayLights::None, ["Water Surface", "No Lights"]),
        (
            Sealed,
            RunwayLights::FullTime,
            ["Sealed Surface", "Full Time Lights"],
        ),
        (
            Unknown,
            RunwayLights::FullTime,
            ["Surface Unknown", "Full Time Lights"],
        ),
    ] {
        let runway = field.runways.first_mut().unwrap();
        (runway.surface, runway.lights) = (surface, lights);
        field.point.ident = called(&format!("K{}", surface.word().to_uppercase()));
        crew.flier.world.fields = vec![field.clone()];
        look_up(&mut crew, &field.point.ident);
        assert_eq!(crew.lettered("Military Airport"), 1);
        assert_eq!(words.map(|text| crew.lettered(text)), [1, 1], "{surface:?}");
    }
}

#[test]
fn an_intersection_tells_its_region_and_where_it_is() {
    let mut crew = Crew::aboard();
    look_up(&mut crew, "GAMMA");
    let suite = &crew.flier.suite;
    let gamma = crew
        .flier
        .world
        .named("GAMMA", suite.sensed.gps.unwrap().at)
        .remove(0);
    let here = suite.sensed.gps.unwrap().at;
    let bearing = compass(to_magnetic(suite, here.course_deg(gamma.at)));
    let miles = distance(here.distance_nm(gamma.at));
    let ink = Ink::of(crew.frame());
    assert_eq!(ink.measured(&bearing, "°M"), 1);
    assert_eq!(ink.measured(&miles, "NM"), 1);
    // The letter of the hemisphere stands apart from the figures.
    let [north, west] = written(gamma.at, suite.settings.position);
    let [north, west] = [&north, &west].map(|line| line[1..].trim_start().to_owned());
    for text in ["Intersection", "XX", "Brg", "Dist", &north, &west] {
        let shown = ink.words.iter().filter(|word| word.text == text).count();
        assert_eq!(shown, 1, "{text}");
    }
}

/// "Dist 0ft" in the figure of 190-02472-00 Rev. F, section 5.4.
#[test]
fn a_short_distance_to_a_waypoint_is_told_in_feet() {
    let mut crew = Crew::aboard();
    look_up(&mut crew, "GAMMA");
    let gps = crew.flier.suite.sensed.gps.unwrap().at;
    let gamma = crew.flier.world.named("GAMMA", gps).remove(0).at;
    for (nm, in_feet) in [(0.0, true), (0.1, true), (0.2, false)] {
        let here = gamma.moved(90.0, nm);
        crew.flier.suite.sensed.gps.as_mut().unwrap().at = here;
        crew.look();
        let nm = here.distance_nm(gamma);
        let ink = Ink::of(crew.frame());
        let feet = ink.measured(&format!("{:.0}", nm * FEET_PER_NM), "ft");
        assert_eq!(feet > 0, in_feet, "{nm}");
        assert_eq!(ink.measured(&distance(nm), "NM") > 0, !in_feet, "{nm}");
    }
}

/// As in the figure of 190-02472-00 Rev. F, section 5.4, on the information on airports.
#[test]
fn a_waypoint_tells_its_region_at_the_right_of_its_first_line() {
    let mut crew = Crew::aboard();
    let kinds = [
        ("KAZZ", PointKind::Airport),
        ("AZFIX", PointKind::Fix),
        ("AZV", PointKind::Vor),
        ("AZN", PointKind::Ndb),
    ];
    for (ident, kind) in kinds {
        let mut there = point(ident, kind, 0.0, 0.0);
        there.region = called("AZ");
        there.at = LatLon::new(33.4, -112.0);
        crew.flier.world.more.push(there);
    }
    for (ident, _) in kinds {
        look_up(&mut crew, ident);
        assert_eq!(crew.lettered("SW USA"), 1, "{ident}");
        let ink = Ink::of(crew.frame());
        let region = ink.words.iter().find(|word| word.text == "SW USA").unwrap();
        // The code of a station keeps the end of the line, and the region stands before it.
        let code = ink.fills.iter().filter(|fill| {
            fill.colour == Theme::WHITE
                && (fill.over.h - 3.0).abs() < 0.1
                && (fill.at.y - region.at.y).abs() < 1.0
        });
        assert!(code.clone().all(|part| part.over.x > region.at.x + 8.0));
        assert_eq!(code.count() > 0, matches!(ident, "AZV" | "AZN"), "{ident}");
    }
    look_up(&mut crew, "KTST");
    assert_eq!(crew.lettered("USA"), 0);
}

#[test]
fn a_frequency_that_is_only_called_or_only_heard_says_so() {
    let mut crew = Crew::aboard();
    look_up(&mut crew, "KTST");
    crew.tap(&Act::Tab(Tabs::Waypoint, FREQUENCIES));
    let page = area(&crew.flier.suite);
    let ink = Ink::of(crew.frame());
    for name in ["ATIS  RX", "Other  TX", "Unicom  *", "ILS 09"] {
        assert!(ink.says(page, name), "{name}");
    }
}

#[test]
fn an_approach_is_selected_from_the_menu_of_the_page_of_its_airport() {
    let mut crew = alone();
    let approaches = |ident: &str| Popup::Procedures {
        airport: ident.to_owned(),
        kind: ProcedureKind::Approach,
    };
    look_up(&mut crew, "KTST");
    crew.key(Key::Menu);
    crew.tap(&Act::Instead(approaches("KTST")));
    assert_eq!(crew.top(), Some(&approaches("KTST")));
    // There is none to a station.
    crew.key(Key::Back);
    look_up(&mut crew, "ELM");
    crew.key(Key::Menu);
    assert!(!crew.offers(|act| *act == Act::Instead(approaches("ELM"))));
}
