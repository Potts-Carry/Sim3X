//! What the tables of the country's authority add to its airports and stations.

use alloc::borrow::ToOwned;

use crate::navdata::{
    Airport, FuelKind, NavPoint, NavaidKind, StationClass, StationFacts, Traffic, Voice,
};

/// The city of a station, its class, and the range it answers on.
type Station = (
    &'static str,
    &'static str,
    Option<StationClass>,
    Option<(&'static str, u32)>,
);

const STATIONS: [Station; 6] = [
    ("TSV", "TEST TOWN", Some(StationClass::High), None),
    ("COL", "COLEMAN", Some(StationClass::Low), None),
    ("ELM", "ELMWOOD", Some(StationClass::Terminal), None),
    ("FD", "FORDHAM", Some(StationClass::Medium), None),
    ("TS", "TEST TOWN", Some(StationClass::Locator), None),
    ("XFS", "GAMMA MILLS", None, Some(("COL", 113_400))),
];

/// The runway ends whose traffic turns right.
const RIGHT: [(&str, &str); 2] = [("KTST", "27"), ("KCOL", "31")];

/// Adds what the tables say of `airport`.
pub(super) fn complete(airport: &mut Airport) {
    let ident = airport.point.ident.as_str();
    for end in airport.runways.iter_mut().flat_map(|r| &mut r.ends) {
        let right = RIGHT.contains(&(ident, end.ident.as_str()));
        end.traffic = Some(if right { Traffic::Right } else { Traffic::Left });
    }
    if airport.fuel == Some(true) {
        airport.fuels.push(FuelKind::Avgas);
        if airport.point.longest_runway_ft > Some(5_000.0) {
            airport.fuels.push(FuelKind::Jet);
        }
    }
}

/// What the tables say of the station at `point`.
pub(super) fn station(point: &NavPoint) -> Option<StationFacts> {
    let mut known = STATIONS.iter();
    let (_, city, class, voice) = known.find(|station| station.0 == point.ident)?;
    Some(StationFacts {
        city: (*city).to_owned(),
        class: *class,
        voice: voice.map(|(ident, khz)| Voice {
            ident: ident.to_owned(),
            khz,
        }),
    })
}

/// What a beacon is to a chart, now that its class is known.
pub(super) fn beacon(point: &NavPoint, kind: NavaidKind) -> NavaidKind {
    let class = station(point).and_then(|station| station.class);
    if kind == NavaidKind::Ndb && class == Some(StationClass::Locator) {
        NavaidKind::Locator
    } else {
        kind
    }
}
