//! Navaids, fixes, small airfields and radio sites from a waypoint pack.

#[cfg(test)]
mod tests;

use flightbag_core::waypoints::FLAG_FIX_CNF;
use flightbag_core::{
    AgencyFreqSite, AirportDatabase, CommFrequencyRole, CommIndex, NavPointKind, NavPointRecord,
    SimWptIndex,
};
use sim3x_avionics::earth::LatLon;
use sim3x_avionics::navdata::{
    NavPoint, NavaidKind, NavaidMark, PointKind, Region, StationClass, UserSymbol, region,
};

use crate::airports::by_code_at;
use crate::left_out::LeftOut;
use crate::marks::navaid;
use crate::places::Place;
use crate::published::Published;

const FEET_PER_RUNWAY_UNIT: f64 = 100.0;

/// What a waypoint pack adds to the embedded airports.
#[derive(Debug, Default)]
pub(crate) struct Supplement {
    pub(crate) places: Vec<Place>,
    /// What they send.
    pub(crate) marks: Vec<NavaidMark>,
}

/// What `pack` and the FAA's tables add to `airports`.
pub(crate) fn supplement(
    pack: Option<&SimWptIndex>,
    airports: &AirportDatabase,
    published: Option<&Published>,
    left_out: &mut LeftOut,
) -> Supplement {
    let mut added = Supplement::default();
    for record in pack.map_or(&[][..], SimWptIndex::records) {
        let at = LatLon::new(record.lat_deg, record.lon_deg);
        if record.kind == NavPointKind::Airport && by_code_at(airports, &record.ident, at).is_some()
        {
            continue;
        }
        let Some(place) = place(record, at, left_out) else {
            continue;
        };
        // A pack has a test transmitter as a range like any other.
        let tests = |tables: &Published| tables.is_test_transmitter(&record.ident, at);
        if place.point.kind == PointKind::Vor && published.is_some_and(tests) {
            continue;
        }
        added.marks.extend(navaid(&place.point, record));
        added.places.push(place);
    }
    if let Some(published) = published {
        added.complete(published);
    }
    // The tables have the place of each antenna, and a pack that of the airport it serves.
    match (published, pack.and_then(SimWptIndex::comms)) {
        (Some(published), _) => added.places.extend(published.sites(left_out)),
        (None, Some(comms)) => added.places.extend(radio_sites(comms, left_out)),
        (None, None) => {}
    }
    added
}

impl Supplement {
    /// Adds the cities and the classes the FAA's tables have.
    fn complete(&mut self, published: &Published) {
        for place in &mut self.places {
            let stands = matches!(place.point.kind, PointKind::Vor | PointKind::Ndb);
            if let Some(station) = stands.then(|| published.station(&place.point)).flatten() {
                place.city = station.city;
            }
        }
        for mark in &mut self.marks {
            let class = published.station(&mark.point).and_then(|known| known.class);
            if mark.kind == NavaidKind::Ndb && class == Some(StationClass::Locator) {
                mark.kind = NavaidKind::Locator;
            }
        }
    }
}

fn place(record: &NavPointRecord, at: LatLon, left_out: &mut LeftOut) -> Option<Place> {
    let kind = match record.kind {
        NavPointKind::Airport => PointKind::Airport,
        NavPointKind::Vor | NavPointKind::VorDme | NavPointKind::Vortac => PointKind::Vor,
        NavPointKind::Ndb | NavPointKind::NdbDme => PointKind::Ndb,
        // A station that gives distance but no radial is no range a pilot can fly, yet
        // airways and procedures still use its place.
        NavPointKind::Dme | NavPointKind::Tacan | NavPointKind::Fix => PointKind::Fix,
        NavPointKind::VfrWaypoint => PointKind::VisualPoint,
        // The avionics would offer these to an aeroplane as airports.
        NavPointKind::Heliport | NavPointKind::SeaplaneBase => return None,
        NavPointKind::PlanetarySite => return None,
    };
    let (name, city, khz) = describe(record);
    Some(Place {
        point: NavPoint {
            ident: left_out.ident(&record.ident)?,
            name: left_out.name(&name),
            region: region(&record.state),
            kind,
            at,
            elevation_ft: None,
            khz,
            longest_runway_ft: (kind == PointKind::Airport && record.aux1 > 0)
                .then(|| f64::from(record.aux1) * FEET_PER_RUNWAY_UNIT),
            towered: false,
            symbol: UserSymbol::Waypoint,
        },
        city,
        unlisted: kind == PointKind::Airport || record.flags & FLAG_FIX_CNF != 0,
    })
}

/// The name, the city and the frequency a record's one line of description holds.
fn describe(record: &NavPointRecord) -> (String, String, Option<u32>) {
    match record.kind {
        NavPointKind::Airport => match record.name.rsplit_once(" - ") {
            Some((name, city)) => (name.to_owned(), city.to_owned(), None),
            None => (record.name.clone(), String::new(), None),
        },
        // A fix is described by the centre that controls it, which is no name.
        NavPointKind::Fix | NavPointKind::VfrWaypoint => (String::new(), String::new(), None),
        _ => match station(&record.name) {
            Some((name, khz)) => (name.to_owned(), String::new(), Some(khz)),
            None => (record.name.clone(), String::new(), None),
        },
    }
}

/// Splits `Dupont (114 MHz)` into its name and its frequency in kilohertz.
fn station(described: &str) -> Option<(&str, u32)> {
    let (name, tuned) = described.strip_suffix(')')?.rsplit_once(" (")?;
    let (number, unit) = tuned.split_once(' ')?;
    let khz_per_unit = match unit {
        "MHz" => 1_000.0,
        "kHz" => 1.0,
        _ => return None,
    };
    let khz = (number.parse::<f64>().ok()? * khz_per_unit).round();
    (khz > 0.0 && khz < 1e6).then_some((name, khz as u32))
}

/// The remote radios a pack has.
fn radio_sites(comms: &CommIndex, left_out: &mut LeftOut) -> Vec<Place> {
    let kinds = [
        (CommFrequencyRole::Center, PointKind::Centre),
        (CommFrequencyRole::Fss, PointKind::FlightService),
    ];
    let mut places = Vec::new();
    for site in &comms.agency_sites {
        for (role, kind) in kinds {
            places.extend(radio_site(site, role, kind, left_out));
        }
    }
    places
}

fn radio_site(
    site: &AgencyFreqSite,
    role: CommFrequencyRole,
    kind: PointKind,
    left_out: &mut LeftOut,
) -> Option<Place> {
    let civil = || {
        site.frequencies
            .iter()
            .filter(|record| record.role == role && record.freq_khz > 0 && record.is_vhf())
    };
    // A centre works low and high sectors from one site; this flight deck flies low ones.
    let tuned = civil()
        .find(|record| record.sector.to_uppercase().contains("LOW"))
        .or_else(|| civil().next())?;
    Some(Place {
        point: NavPoint {
            ident: left_out.ident(&site.agency_id)?,
            name: left_out.name(&site.agency_name),
            region: Region::EMPTY,
            kind,
            at: LatLon::new(site.lat_deg, site.lon_deg),
            elevation_ft: None,
            khz: Some(tuned.freq_khz),
            longest_runway_ft: None,
            towered: false,
            symbol: UserSymbol::Waypoint,
        },
        city: String::new(),
        unlisted: false,
    })
}
