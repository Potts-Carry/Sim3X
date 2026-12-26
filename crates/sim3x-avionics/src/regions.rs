//! The regions of the world a waypoint is told to lie in.
//!
//! The conterminous United States are divided as in the seven volumes of the Chart Supplement:
//! Federal Aviation Administration, Interagency Air Committee Specification 8, January 2022,
//! chapter 1. A state's code in the database is also the code of a country elsewhere (`CA` is
//! California and Canada), so a region counts only within its own bounds.

use crate::earth::LatLon;

/// A region: its name, the codes of its states, and the bounds of their waypoints, degrees:
/// south, north, west and east.
struct Region {
    name: &'static str,
    states: &'static [&'static str],
    bounds: [f64; 4],
}

const REGIONS: [Region; 8] = [
    Region {
        name: "NE USA",
        states: &[
            "CT", "DC", "DE", "MA", "MD", "ME", "NH", "NJ", "NY", "PA", "RI", "VA", "VT", "WV",
        ],
        bounds: [35.0, 48.5, -85.0, -64.0],
    },
    Region {
        name: "SE USA",
        states: &["AL", "FL", "GA", "KY", "NC", "SC", "TN"],
        bounds: [23.0, 40.0, -92.0, -73.0],
    },
    Region {
        name: "SE USA",
        states: &["PR", "VI"],
        bounds: [16.0, 21.0, -69.0, -63.0],
    },
    Region {
        name: "NC USA",
        states: &["IA", "KS", "MN", "MO", "ND", "NE", "SD"],
        bounds: [35.0, 50.0, -105.5, -88.0],
    },
    Region {
        name: "SC USA",
        states: &["AR", "LA", "MS", "OK", "TX"],
        bounds: [24.0, 38.0, -108.0, -87.0],
    },
    Region {
        name: "EC USA",
        states: &["IL", "IN", "MI", "OH", "WI"],
        bounds: [36.0, 49.5, -94.0, -79.5],
    },
    Region {
        name: "NW USA",
        states: &["ID", "MT", "OR", "WA", "WY"],
        bounds: [40.0, 50.0, -128.0, -103.0],
    },
    Region {
        name: "SW USA",
        states: &["AZ", "CA", "CO", "NM", "NV", "UT"],
        bounds: [30.0, 43.0, -127.0, -101.0],
    },
];

/// The region of a place `at` whose state or country has the code `state`, when it is one of
/// the conterminous United States, Puerto Rico or the Virgin Islands.
#[must_use]
pub fn region(state: &str, at: LatLon) -> Option<&'static str> {
    let holds = |region: &&Region| {
        let [south, north, west, east] = region.bounds;
        let within = (south..=north).contains(&at.lat_deg) && (west..=east).contains(&at.lon_deg);
        within && region.states.contains(&state)
    };
    REGIONS.iter().find(holds).map(|region| region.name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_state_lies_in_the_region_of_its_volume() {
        for (state, lat, lon, name) in [
            ("AZ", 33.4, -112.0, "SW USA"),
            ("CA", 37.6, -122.4, "SW USA"),
            ("WA", 47.4, -122.3, "NW USA"),
            ("KS", 37.6, -97.4, "NC USA"),
            ("TX", 32.9, -97.0, "SC USA"),
            ("OH", 40.0, -82.9, "EC USA"),
            ("KY", 38.2, -85.7, "SE USA"),
            ("PR", 18.4, -66.0, "SE USA"),
            ("DE", 39.1, -75.5, "NE USA"),
        ] {
            assert_eq!(region(state, LatLon::new(lat, lon)), Some(name), "{state}");
        }
    }

    #[test]
    fn a_country_with_the_code_of_a_state_is_not_taken_for_it() {
        for (country, lat, lon) in [
            // Canada, Germany, Israel and the Cayman Islands.
            ("CA", 49.2, -123.2),
            ("CA", 43.7, -79.6),
            ("DE", 50.0, 8.6),
            ("IL", 32.0, 34.9),
            ("KY", 19.3, -81.4),
            ("", 39.0, -75.5),
        ] {
            assert_eq!(region(country, LatLon::new(lat, lon)), None, "{country}");
        }
    }

    #[test]
    fn every_state_is_in_one_region() {
        let all = || REGIONS.iter().flat_map(|region| region.states);
        // The forty-eight, the capital's district and the two islands.
        assert_eq!(all().count(), 51);
        for state in all() {
            assert_eq!(all().filter(|other| *other == state).count(), 1, "{state}");
        }
    }
}
