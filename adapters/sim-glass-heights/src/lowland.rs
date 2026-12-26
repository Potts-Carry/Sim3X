// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Dry land that lies far below the level of the seas.
//!
//! The tiles have the depth of the sea where there is sea, and do not say which of the ground
//! below sea level is dry. The land that lies deep is known, and there is little of it: it
//! is listed here. What is below sea level anywhere else is taken for water, whose surface is at
//! 0. Of low land that is missing here the ground is so told too high by its depth: an
//! alert comes early over it, and never late.

use avionics_base::earth::LatLon;

/// What a height below the lowest land of a region is.
enum Below {
    /// The bottom of the sea, whose surface is at 0.
    Sea,
    /// The bottom of a lake that lies as low as its shore.
    Lake,
}

/// A region with dry land below sea level.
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
const LOWLANDS: [Lowland; 18] = [
    // The valley of the Jordan and the Dead Sea.
    region([30.3, 33.3], [35.2, 35.8], -440.0, Below::Lake),
    // Death Valley.
    region([35.4, 37.0], [-117.4, -116.4], -90.0, Below::Lake),
    // The Salton Sea, the Imperial Valley and Laguna Salada.
    region([32.0, 33.9], [-116.5, -114.9], -85.0, Below::Lake),
    // The polders of the Netherlands and of Flanders.
    region([51.0, 53.6], [2.5, 7.3], -7.0, Below::Sea),
    // The depressions of Qattara, Siwa and Faiyum.
    region([28.3, 30.65], [23.5, 31.0], -140.0, Below::Lake),
    // The Danakil depression, in two parts beside the Red Sea.
    region([12.9, 14.0], [40.0, 41.4], -130.0, Below::Lake),
    region([14.0, 14.6], [40.0, 40.9], -130.0, Below::Lake),
    // Lake Assal.
    region([11.5, 11.8], [42.2, 42.47], -160.0, Below::Lake),
    // The Turpan depression.
    region([42.3, 43.2], [88.0, 90.3], -160.0, Below::Lake),
    // The Karagiye depression, and the shores of the Caspian Sea around it.
    region([43.2, 43.8], [51.45, 52.3], -135.0, Below::Lake),
    region([36.4, 49.6], [46.0, 54.9], -29.0, Below::Lake),
    // Sarygamysh and Akdzhakaya.
    region([39.5, 42.5], [56.0, 58.5], -85.0, Below::Lake),
    // The salt lakes of Melrhir and Gharsa.
    region([33.6, 34.8], [5.8, 8.2], -40.0, Below::Lake),
    // Sebkha Tah.
    region([27.5, 27.95], [-12.95, -12.3], -60.0, Below::Lake),
    // Lake Eyre.
    region([-29.8, -27.4], [136.3, 138.4], -16.0, Below::Lake),
    // Laguna del Carbon and the Bajo del Gualicho.
    region([-49.8, -49.3], [-68.7, -68.0], -110.0, Below::Lake),
    region([-40.6, -40.0], [-65.9, -64.9], -75.0, Below::Lake),
    // Lake Enriquillo.
    region([18.3, 18.7], [-72.2, -71.2], -50.0, Below::Lake),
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
