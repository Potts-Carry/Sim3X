// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Dry land that lies far below the level of the seas.
//!
//! The tiles have the depth of the sea where there is sea, and do not say which of the ground
//! below sea level is dry. The land that lies more than 5 m deep is known, and there is little of
//! it: it is listed here. What is below sea level anywhere else is taken for water, whose surface
//! is at 0. Of low land that is missing here the ground is so told too high by its depth: an
//! alert comes early over it, and never late. That holds for land of 5 m or less, which is left
//! out, such as New Orleans, the marshes of northern Germany and the English Fens: there the same
//! height would tell shallow sea too low.
//!
//! # Sources
//!
//! Each region names where its depth is from:
//!
//! - *Factbook*: "lowest point" of the country in The World Factbook,
//!   <https://github.com/factbook/factbook.json>.
//! - *List*: <https://en.wikipedia.org/wiki/List_of_places_on_land_with_elevations_below_sea_level>.
//! - Any other source stands beside the region.
//!
//! The regions are drawn with room to spare around the lakes and salt pans as OpenStreetMap has
//! them (<https://nominatim.openstreetmap.org>) or around the position that Wikipedia gives, so
//! that no open sea is within, but for the regions of [`Below::Sea`]. They are checked against
//! the airports below sea level in the tables of OurAirports
//! (<https://ourairports.com/data/>): see the tests.

use avionics_base::earth::LatLon;

#[cfg(test)]
mod tests;

/// What a height below the lowest land of a region is.
enum Below {
    /// The bottom of the sea, whose surface is at 0.
    Sea,
    /// The bottom of a lake that lies as low as its shore.
    Lake,
}

/// A region with dry land more than 5 m below sea level.
pub(crate) struct Lowland {
    /// From south to north, degrees.
    lat: [f64; 2],
    /// From west to east, degrees.
    lon: [f64; 2],
    /// Its lowest land, metres above mean sea level.
    lowest_m: f64,
    below: Below,
}

const fn region(lat: [f64; 2], lon: [f64; 2], lowest_m: f64, below: Below) -> Lowland {
    Lowland {
        lat,
        lon,
        lowest_m,
        below,
    }
}

/// The regions. Of two that overlap the first counts.
const LOWLANDS: [Lowland; 28] = [
    // The Dead Sea, the north of the Arabah and the valley of the Jordan. List.
    region([30.3, 31.9], [35.0, 35.8], -442.0, Below::Lake),
    region([31.9, 33.3], [35.2, 35.8], -442.0, Below::Lake),
    // Death Valley. Factbook, United States.
    region([35.4, 37.0], [-117.4, -116.4], -86.0, Below::Lake),
    // The Salton Sea, the Coachella and Imperial Valleys and Laguna Salada: 236 ft by
    // https://en.wikipedia.org/wiki/Salton_Trough.
    region([32.0, 33.9], [-116.5, -114.9], -72.0, Below::Lake),
    // The islands of the Sacramento-San Joaquin Delta: up to 26 ft and more by
    // https://www.usgs.gov/special-topics/san-francisco-bay-and-sacramento-san-joaquin-delta-estuary/science/delta-island.
    region([37.7, 38.4], [-121.95, -121.2], -8.0, Below::Sea),
    // The polders of the Netherlands and of Flanders. Factbook, Netherlands.
    region([51.0, 53.6], [2.5, 7.3], -7.0, Below::Sea),
    // Lammefjord. Factbook, Denmark.
    region([55.7, 55.9], [11.4, 11.8], -7.0, Below::Sea),
    // The depressions of Qattara, Siwa, Wadi El Natrun and Faiyum. Factbook, Egypt.
    region([28.3, 30.65], [23.5, 31.0], -133.0, Below::Lake),
    // Sabkhat Ghuzayyil. Factbook, Libya.
    region([29.3, 30.1], [19.0, 20.5], -47.0, Below::Lake),
    // The Danakil depression, in two parts beside the Red Sea. Factbook, Ethiopia.
    region([12.9, 14.0], [40.0, 41.4], -125.0, Below::Lake),
    region([14.0, 14.6], [40.0, 40.9], -125.0, Below::Lake),
    // Lake Assal. Factbook, Djibouti.
    region([11.5, 11.8], [42.2, 42.47], -155.0, Below::Lake),
    // The Turpan depression. Factbook, China.
    region([42.3, 43.2], [88.0, 90.3], -154.0, Below::Lake),
    // The Karagiye depression. Factbook, Kazakhstan.
    region([43.2, 43.8], [51.45, 52.3], -132.0, Below::Lake),
    // The Karynzharyk depression: https://www.advantour.com/kazakhstan/mangystau/karynzharyk.htm.
    region([42.3, 43.7], [53.3, 55.2], -75.0, Below::Lake),
    // The Caspian Sea with its shores and the valley of the lower Volga. Factbook, Russia.
    region([36.4, 50.0], [44.4, 54.9], -28.0, Below::Lake),
    // Sarygamysh and Akjagaya. Factbook, Turkmenistan.
    region([39.5, 42.5], [56.0, 58.8], -81.0, Below::Lake),
    // The salt lakes of Melrhir and Gharsa. Factbook, Algeria.
    region([33.6, 34.8], [5.8, 8.2], -40.0, Below::Lake),
    // Sebkha Tah. Factbook, Morocco.
    region([27.5, 27.85], [-12.95, -12.3], -59.0, Below::Lake),
    // Lake Eyre and Lake Frome. List.
    region([-29.8, -27.4], [136.3, 138.4], -16.0, Below::Lake),
    region([-31.2, -30.2], [139.4, 140.1], -6.0, Below::Lake),
    // Laguna del Carbon: https://es.wikipedia.org/wiki/Gran_Bajo_de_San_Juli%C3%A1n.
    region([-49.8, -49.3], [-68.7, -68.0], -107.0, Below::Lake),
    // The Bajo del Gualicho: https://es.wikipedia.org/wiki/Gran_Bajo_del_Gualicho.
    region([-40.6, -40.0], [-65.9, -64.9], -73.0, Below::Lake),
    // The salt pans of the Valdes peninsula. List.
    region([-42.67, -42.5], [-64.04, -63.8], -42.0, Below::Sea),
    // Salinas Chicas in Villarino: 40 m by
    // https://www.lanacion.com.ar/sociedad/salinas-chicas-laguna-color-nacar-del-sur-nid2318667/.
    region([-38.85, -38.65], [-63.1, -62.8], -40.0, Below::Lake),
    // The Sechura depression. List.
    region([-6.2, -5.95], [-80.95, -80.6], -34.0, Below::Lake),
    // Lake Enriquillo. Factbook, Dominican Republic.
    region([18.3, 18.7], [-72.2, -71.2], -46.0, Below::Lake),
    // The shore of Lake Maracaibo at Lagunillas. List.
    region([9.9, 10.35], [-71.3, -70.9], -12.0, Below::Sea),
];

impl Lowland {
    fn holds(&self, at: LatLon) -> bool {
        let within = |[from, to]: [f64; 2], deg: f64| (from..=to).contains(&deg);
        within(self.lat, at.lat_deg) && within(self.lon, at.lon_deg)
    }

    fn meets(&self, [north_west, south_east]: [LatLon; 2]) -> bool {
        let [south, north] = self.lat;
        let [west, east] = self.lon;
        south <= north_west.lat_deg
            && north >= south_east.lat_deg
            && west <= south_east.lon_deg
            && east >= north_west.lon_deg
    }
}

/// The regions that a tile with these corners reaches into.
pub(crate) fn within(corners: [LatLon; 2]) -> Vec<&'static Lowland> {
    LOWLANDS
        .iter()
        .filter(|region| region.meets(corners))
        .collect()
}

/// The lowest land at `at` by the `regions` around it, and what the surface of all that is lower
/// lies at, metres.
pub(crate) fn lowest_m(regions: &[&Lowland], at: LatLon) -> (f64, f64) {
    let here = regions.iter().find(|region| region.holds(at));
    here.map_or((0.0, 0.0), |region| {
        let surface_m = match region.below {
            Below::Sea => 0.0,
            Below::Lake => region.lowest_m,
        };
        (region.lowest_m, surface_m)
    })
}
