//! The time zone of a place.
//!
//! The outlines of the zones come with the program. They are OpenStreetMap's, under the Open
//! Database License.

use std::sync::Arc;

use sim3x_avionics::earth::LatLon;
use sim3x_avionics::navdata::TimeZone;
use tzf_rs::EmbeddedFinder;

/// The outlines, read in place.
#[derive(Clone, Default)]
pub(crate) struct Zones(Option<Arc<EmbeddedFinder>>);

impl Zones {
    pub(crate) fn embedded() -> Self {
        let read = EmbeddedFinder::from_tzb(tzf_dist::load_lite_tzb());
        let read = read.inspect_err(|error| tracing::warn!(%error, "time zones left out"));
        Self(read.ok().map(Arc::new))
    }

    /// The time the clocks at `at` show; none where they do not follow the rule of the
    /// United States for the summer and are put forward all the same.
    pub(crate) fn at(&self, at: LatLon) -> Option<TimeZone> {
        zone(self.0.as_ref()?.get_tz_name(at.lon_deg, at.lat_deg))
    }
}

/// What the zones of the United States and its neighbours are, by the names of the outlines.
fn zone(name: &str) -> Option<TimeZone> {
    let (hours, daylight) = match name.strip_prefix("America/") {
        Some("Puerto_Rico" | "St_Thomas") => (-4, false),
        Some("New_York" | "Detroit" | "Toronto" | "Nassau" | "Port-au-Prince") => (-5, true),
        Some("Chicago" | "Menominee" | "Winnipeg" | "Matamoros") => (-6, true),
        Some("Denver" | "Boise" | "Edmonton" | "Ciudad_Juarez") => (-7, true),
        Some("Phoenix") => (-7, false),
        Some("Los_Angeles" | "Vancouver" | "Tijuana") => (-8, true),
        Some("Anchorage" | "Juneau" | "Sitka" | "Metlakatla" | "Yakutat" | "Nome") => (-9, true),
        Some("Adak") => (-10, true),
        Some("Halifax" | "Moncton") => (-4, true),
        Some("Regina") => (-6, false),
        Some(place) => match place.split_once('/') {
            Some(("Indiana", "Knox" | "Tell_City")) => (-6, true),
            Some(("Indiana" | "Kentucky", _)) => (-5, true),
            Some(("North_Dakota", _)) => (-6, true),
            _ => return None,
        },
        None => match name {
            "Pacific/Honolulu" => (-10, false),
            "Pacific/Pago_Pago" => (-11, false),
            "Pacific/Guam" | "Pacific/Saipan" => (10, false),
            _ => return None,
        },
    };
    Some(TimeZone {
        standard_min: hours * 60,
        daylight,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_place_has_the_time_of_its_own_clocks() {
        let zones = Zones::embedded();
        for (place, lat, lon, expected) in [
            ("Wilmington", 39.6787, -75.6066, Some((-5, true))),
            (
                "Gary, in the central part of Indiana",
                41.616,
                -87.413,
                Some((-6, true)),
            ),
            ("Indianapolis", 39.717, -86.295, Some((-5, true))),
            ("Denver", 39.862, -104.673, Some((-7, true))),
            ("Phoenix", 33.434, -112.012, Some((-7, false))),
            (
                "Window Rock, of the Navajo",
                35.652,
                -109.067,
                Some((-7, true)),
            ),
            ("Seattle", 47.449, -122.309, Some((-8, true))),
            ("Anchorage", 61.174, -149.998, Some((-9, true))),
            ("Adak", 51.878, -176.646, Some((-10, true))),
            ("Honolulu", 21.319, -157.922, Some((-10, false))),
            ("San Juan", 18.439, -66.002, Some((-4, false))),
            ("Guam", 13.483, 144.796, Some((10, false))),
            (
                "London, whose summer begins on another day",
                51.471,
                -0.461,
                None,
            ),
        ] {
            let found = zones.at(LatLon::new(lat, lon));
            let found = found.map(|zone| (zone.standard_min / 60, zone.daylight));
            assert_eq!(found, expected, "{place}");
        }
    }
}
