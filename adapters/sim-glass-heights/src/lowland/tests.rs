// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use avionics_base::earth::{FEET_PER_METRE, LatLon};

use super::{LOWLANDS, lowest_m, within};

/// The airports more than 5 m below sea level in the tables of OurAirports (public domain,
/// <https://ourairports.com/data/>, read in December 2026): place and height in feet.
const LOW_AIRPORTS: [(&str, f64, f64, f64); 39] = [
    ("Qizilagach", 39.01, 48.81, -92.0),
    ("Kyurdamir", 40.27, 48.16, -35.0),
    ("Sitalchay", 40.81, 49.43, -46.0),
    ("Badr El Din", 29.87, 27.95, -69.0),
    ("Ein Yahav", 30.62, 35.20, -164.0),
    ("Bar Yehuda", 31.33, 35.39, -1_266.0),
    ("Ash-Shunah", 31.77, 35.58, -1_207.0),
    ("Bishe Kola", 36.66, 52.35, -79.0),
    ("Nowshahr", 36.66, 51.46, -61.0),
    ("Namakabrud", 36.69, 51.31, -59.0),
    ("Mehtar Kalateh", 36.86, 54.20, -64.0),
    ("Gorgan", 36.91, 54.40, -24.0),
    ("Ramsar", 36.91, 50.69, -70.0),
    ("Rasht", 37.32, 49.62, -40.0),
    ("Zibakenar", 37.45, 49.88, -84.0),
    ("Sarykamys", 45.92, 53.59, -75.0),
    ("Tengiz", 46.30, 53.43, -78.0),
    ("Atyrau", 47.12, 51.82, -72.0),
    ("Hateiba", 29.73, 19.69, -120.0),
    ("Novokayakent", 42.33, 48.03, -39.0),
    ("Astrakhan", 46.28, 48.01, -65.0),
    ("Osypnoy Bugor", 46.29, 48.06, -72.0),
    ("Tri Protoka", 46.33, 48.15, -72.0),
    ("Privolzhskiy", 46.40, 47.89, -66.0),
    ("Ashuluk", 47.42, 47.93, -66.0),
    ("Cheleken", 39.41, 53.20, -43.0),
    ("Balkanabat", 39.68, 54.21, -26.0),
    ("Yangadzha", 40.04, 53.33, -20.0),
    ("Garabogaz", 41.55, 52.61, -77.0),
    ("El Centro", 32.83, -115.67, -42.0),
    ("Imperial", 32.84, -115.57, -54.0),
    ("Brawley", 32.99, -115.52, -128.0),
    ("Val-Air", 33.01, -115.47, -135.0),
    ("Calipatria", 33.13, -115.52, -182.0),
    ("Salton Sea", 33.24, -115.95, -84.0),
    ("Thermal", 33.63, -116.16, -115.0),
    ("Furnace Creek", 36.46, -116.88, -210.0),
    ("Heritage Field", 37.99, -121.49, -24.0),
    // Less deep, and the busiest of all.
    ("Schiphol", 52.31, 4.76, -11.0),
];

#[test]
fn every_airport_far_below_the_sea_stays_where_it_is() {
    for (name, lat, lon, feet) in LOW_AIRPORTS {
        let at = LatLon::new(lat, lon);
        let (lowest, _) = lowest_m(&within([at, at]), at);
        let m = feet / FEET_PER_METRE;
        assert!(m >= lowest - 0.1, "{name}: {m} m, lowest land {lowest} m");
    }
}

#[test]
fn land_that_is_not_listed_is_at_the_level_of_the_sea() {
    for (name, lat, lon) in [
        ("New Orleans", 29.99, -90.05),
        ("the Gulf of Sidra", 30.6, 19.3),
        ("Haifa Bay", 32.85, 35.03),
        ("the Atlantic at Tarfaya", 27.95, -12.97),
        ("the Gulf of California", 31.6, -114.6),
        ("the Black Sea", 43.0, 38.0),
    ] {
        let at = LatLon::new(lat, lon);
        assert_eq!(lowest_m(&within([at, at]), at), (0.0, 0.0), "{name}");
    }
}

#[test]
fn a_region_runs_from_south_west_to_north_east() {
    for region in &LOWLANDS {
        let ([south, north], [west, east]) = (region.lat, region.lon);
        assert!(south < north && west < east, "{south} {west}");
        assert!(region.lowest_m < -5.0, "{south} {west}");
    }
}
