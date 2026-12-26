//! What the FAA's tables say of airports and stations that no pack has: fuel, the ground
//! runways are made of, traffic patterns, radio channels, landing aids, classes, cities and
//! radio outlets.
//!
//! The file has the FAA's own codes, and what they mean is told here. Where a table is
//! silent or has a code of no clear meaning, what is known from elsewhere stands.

mod channels;
mod codes;
#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

use serde::Deserialize;
use sim3x_avionics::earth::LatLon;
use sim3x_avionics::navdata::{Airport, NavPoint, PointKind, Runway, StationFacts, Voice};

use crate::left_out::LeftOut;
use crate::places::Place;
pub(crate) use channels::common;
use channels::{Channel, Localizer};

/// An airport of the tables is one of that identifier no farther away, nautical miles.
const SAME_AIRPORT_NM: f64 = 5.0;
/// The same for a station: two beacons of one identifier can stand in one state.
const SAME_STATION_NM: f64 = 0.5;
/// What the tables call a transmitter that receivers are tested with.
const TEST_TRANSMITTER: &str = "VOT";
/// The frequency of distress, which every station guards and nobody is to be sent to.
const DISTRESS_KHZ: u32 = 121_500;

/// The member of the directory's file called `tables`.
#[derive(Deserialize)]
struct Tables {
    places: Vec<LandingPlace>,
    stations: Vec<Station>,
    outlets: Vec<Outlet>,
    channels: BTreeMap<String, Vec<Channel>>,
    localizers: BTreeMap<String, Vec<Localizer>>,
}

/// Identifiers, latitude, longitude, codes of the fuel, and the runways.
#[derive(Clone, Deserialize)]
struct LandingPlace(Vec<String>, f64, f64, String, Vec<PublishedRunway>);

/// The code of the surface, and each end with whether its traffic turns right.
#[derive(Clone, Deserialize)]
struct PublishedRunway(String, (String, String), (String, String));

/// Identifier, kind, latitude, longitude, class of a range, class of a beacon, and city.
#[derive(Clone, Deserialize)]
struct Station(String, String, f64, f64, String, String, String);

/// Facility, name, kind, latitude, longitude, frequencies with their sectors, and the range
/// it answers on.
#[derive(Clone, Deserialize)]
struct Outlet(
    String,
    String,
    String,
    f64,
    f64,
    Vec<(f64, String)>,
    Option<(String, f64)>,
);

/// The tables, found by identifier.
#[derive(Clone)]
pub(crate) struct Published {
    airports: BTreeMap<String, LandingPlace>,
    stations: BTreeMap<String, Vec<Station>>,
    outlets: Vec<Outlet>,
    channels: BTreeMap<String, Vec<Channel>>,
    localizers: BTreeMap<String, Vec<Localizer>>,
}

fn khz(mhz: f64) -> u32 {
    (mhz * 1_000.0).round() as u32
}

/// The number of a runway end as it is painted: `9` and `09` are one.
fn number(end: &str) -> &str {
    end.trim_start_matches('0')
}

impl Published {
    pub(crate) fn read(json: &[u8]) -> Result<Self, serde_json::Error> {
        let tables: Tables = serde_json::from_slice(json)?;
        let mut airports = BTreeMap::new();
        for place in tables.places {
            for ident in &place.0 {
                airports
                    .entry(ident.clone())
                    .or_insert_with(|| place.clone());
            }
        }
        let mut stations: BTreeMap<String, Vec<Station>> = BTreeMap::new();
        for station in tables.stations {
            let of_name = stations.entry(station.0.clone()).or_default();
            of_name.push(station);
        }
        Ok(Self {
            airports,
            stations,
            outlets: tables.outlets,
            channels: tables.channels,
            localizers: tables.localizers,
        })
    }

    /// Adds what the tables say to what else is known of `airport`.
    pub(crate) fn complete(&self, airport: &mut Airport) {
        let place = self.airports.get(&*airport.point.ident).filter(|place| {
            LatLon::new(place.1, place.2).distance_nm(airport.point.at) <= SAME_AIRPORT_NM
        });
        let Some(LandingPlace(idents, _, _, fuel, runways)) = place else {
            return;
        };
        let kinds = codes::fuels(fuel);
        if !kinds.is_empty() {
            airport.fuel = Some(true);
            airport.fuels = kinds;
        }
        for runway in &mut airport.runways {
            surface_and_traffic(runway, runways);
        }
        // The channels are under the FAA's own identifier, one of those of the place.
        let channels = idents.iter().find_map(|ident| self.channels.get(ident));
        if let Some(channels) = channels {
            airport.frequencies = channels::list(channels);
        }
        let aids = idents.iter().find_map(|ident| self.localizers.get(ident));
        let aids = aids.map_or_else(Vec::new, |aids| channels::landing_aids(aids));
        airport.frequencies.extend(aids);
    }

    /// What the tables say of the navaid or radio site at `point`.
    pub(crate) fn station(&self, point: &NavPoint) -> Option<StationFacts> {
        let near = |lat, lon| LatLon::new(lat, lon).distance_nm(point.at) <= SAME_STATION_NM;
        if let Some(kind) = Outlet::kind(point.kind) {
            let mut sites = self.outlets.iter();
            let site = sites.find(|o| o.0 == *point.ident && o.2 == kind && near(o.3, o.4))?;
            return Some(StationFacts {
                voice: site.6.as_ref().map(|(ident, mhz)| Voice {
                    ident: ident.clone(),
                    khz: khz(*mhz),
                }),
                ..StationFacts::default()
            });
        }
        let beacon = point.kind == PointKind::Ndb;
        let station = self.nearest(&point.ident, point.at, beacon)?;
        Some(StationFacts {
            city: station.6.clone(),
            class: codes::class(&station.4, &station.5),
            voice: None,
        })
    }

    /// Whether the station `ident` at `at` is a transmitter that receivers are tested with. It
    /// sends the same radial in every direction, so nobody can navigate by it. Its identifier is
    /// often that of a range, which can stand on the same airport.
    pub(crate) fn is_test_transmitter(&self, ident: &str, at: LatLon) -> bool {
        let station = self.nearest(ident, at, false);
        station.is_some_and(|station| station.1 == TEST_TRANSMITTER)
    }

    /// The beacon, or the station that is none, of that identifier that stands at `at`.
    fn nearest(&self, ident: &str, at: LatLon, beacon: bool) -> Option<&Station> {
        let of_kind = |station: &&Station| station.1.contains("NDB") == beacon;
        let stations = self.stations.get(ident)?.iter().filter(of_kind);
        let away = stations.map(|s| (LatLon::new(s.2, s.3).distance_nm(at), s));
        let near = away.filter(|(nm, _)| *nm <= SAME_STATION_NM);
        near.min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, s)| s)
    }

    /// The radio sites of the centres and of the flight service stations.
    pub(crate) fn sites(&self, left_out: &mut LeftOut) -> Vec<Place> {
        let sites = self.outlets.iter();
        sites.filter_map(|outlet| outlet.site(left_out)).collect()
    }
}

/// What the tables say of `runway`, which is the one with the same two ends.
fn surface_and_traffic(runway: &mut Runway, published: &[PublishedRunway]) {
    let told = |ident: &str| {
        published.iter().find_map(|PublishedRunway(surface, a, b)| {
            let end = [a, b]
                .into_iter()
                .find(|end| number(&end.0) == number(ident))?;
            Some((surface, codes::traffic(&end.1)))
        })
    };
    for end in &mut runway.ends {
        end.traffic = told(&end.ident).and_then(|(_, traffic)| traffic);
    }
    let [a, b] = [&runway.ends[0], &runway.ends[1]].map(|end| told(&end.ident));
    if let (Some((surface, _)), Some((other, _))) = (a, b)
        && surface == other
        && let Some(surface) = codes::surface(surface)
    {
        runway.surface = surface;
    }
}

impl Outlet {
    /// What the tables call a site of `kind`.
    const fn kind(kind: PointKind) -> Option<&'static str> {
        match kind {
            PointKind::Centre => Some("ARTCC"),
            PointKind::FlightService => Some("FSS"),
            _ => None,
        }
    }

    /// The site with the frequency a pilot in the lower airspace calls it on.
    fn site(&self, left_out: &mut LeftOut) -> Option<Place> {
        let Self(facility, name, kind, lat, lon, channels, _) = self;
        let kinds = [PointKind::Centre, PointKind::FlightService];
        let kind = kinds.into_iter().find(|k| Self::kind(*k) == Some(kind))?;
        let rank = |(mhz, sector): &&(f64, String)| {
            let khz = khz(*mhz);
            let flight_service = (122_000..123_000).contains(&khz);
            let apart = kind == PointKind::FlightService && !flight_service;
            (!sector.contains("LOW"), khz == DISTRESS_KHZ, apart)
        };
        let (mhz, _) = channels.iter().min_by_key(rank)?;
        let mut point = NavPoint::new(left_out.ident(facility)?, kind, LatLon::new(*lat, *lon));
        point.name = left_out.name(name);
        point.khz = Some(khz(*mhz));
        Some(Place {
            point,
            city: String::new(),
            unlisted: false,
        })
    }
}
