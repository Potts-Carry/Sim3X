//! What is known of airports, stations and points.

use sim3x_avionics::demo::{called, point};
use sim3x_avionics::earth::LatLon;
use sim3x_avionics::navdata::{NavDb, PointKind, Usage};

use super::super::crew::Crew;
use super::super::waypoints::look_up;
use super::{Shot, show_page};
use crate::unit::act::{Act, MapAct, Nearest, Page, PointFor, Popup, Tabs};

/// Opens a tab of the page of a waypoint.
fn look(crew: &mut Crew, ident: &str, tab: usize) {
    look_up(crew, ident);
    crew.tap(&Act::Tab(Tabs::Waypoint, tab));
}

/// Puts the compass locator of the field's approach into the country.
fn locator(crew: &mut Crew) -> LatLon {
    let mut locator = point("TS", PointKind::Ndb, 270.0, 4.5);
    locator.khz = Some(365);
    let at = locator.at;
    crew.flier.world.more.push(locator);
    at
}

pub(super) const SHOTS: &[Shot] = &[
    ("22-waypoint-two-runways", |crew| look(crew, "KCOL", 2)),
    ("22-waypoint-runway-chooser", |crew| {
        look(crew, "KCOL", 2);
        crew.tap_on(|act| matches!(act, Act::Open(Popup::Choices(_))));
    }),
    ("22-waypoint-traffic-to-both-sides", |crew| {
        look(crew, "KCOL", 2);
        crew.tap_on(|act| matches!(act, Act::Open(Popup::Choices(_))));
        crew.choose("Runway 13-31");
    }),
    ("22-waypoint-military-field", |crew| {
        let mut field = crew.flier.world.airport("KCOL").unwrap();
        field.point.ident = called("KMIL");
        field.usage = Usage::Military;
        crew.flier.world.fields.push(field);
        look_up(crew, "KMIL");
    }),
    ("22-waypoint-nothing-published", |crew| {
        crew.flier.world.published = false;
        look_up(crew, "ELM");
    }),
    ("22-waypoint-locator", |crew| {
        locator(crew);
        look_up(crew, "TS");
    }),
    ("22-waypoint-intersection", |crew| look_up(crew, "GAMMA")),
    ("22-waypoint-flight-service", |crew| {
        crew.unit.state.show(Page::Nearest(Nearest::FlightService));
        crew.look();
        let answers =
            |act: &Act| matches!(act, Act::Take(PointFor::Look, point) if point.ident == "XFS");
        crew.tap_on(answers);
    }),
    ("20-map-compass-locator", |crew| {
        let at = locator(crew);
        crew.unit.state.map.act(MapAct::Zoom(2));
        crew.unit.state.map.act(MapAct::Go(at));
        crew.unit.state.map.cursor = None;
        show_page(crew, Page::Map);
        crew.pass(2.0);
    }),
];
