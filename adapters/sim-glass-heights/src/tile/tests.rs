// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;
use crate::tests::{picture, picture_of, tile_at};

const NORFOLK: LatLon = LatLon::new(36.9, -75.6);
const COLORADO: LatLon = LatLon::new(39.0, -106.0);

/// The height at the middle of a pixel.
fn at(tile: &Tile, [x, y]: [u32; 2]) -> Option<f64> {
    let part = |pixel: u32| (f64::from(pixel) + 0.5) / f64::from(PIXELS);
    tile.height_m(part(x), part(y))
}

/// What is told of a place where all the tile is as high as `m`.
fn told(place: LatLon, zoom: u8, m: f64) -> f64 {
    let (id, pixel) = tile_at(place, zoom);
    let tile = Tile::read(id, &picture(|_, _| m)).unwrap();
    at(&tile, pixel).unwrap()
}

#[test]
fn a_hill_is_as_high_as_it_was_measured() {
    let id = tile_at(COLORADO, 11).0;
    let slope = |x: u32, _| 2_000.0 + 3.0 * f64::from(x);
    let tile = Tile::read(id, &picture(slope)).unwrap();
    assert_eq!(at(&tile, [0, 9]), Some(2_000.0));
    assert_eq!(at(&tile, [200, 9]), Some(2_600.0));
    let between = tile.height_m(101.0 / 256.0, 0.3).unwrap();
    assert!((between - 2_301.5).abs() < 0.01, "{between}");
}

/// The shelf is nowhere deep, and still it is the sea.
#[test]
fn the_sea_is_its_surface_whether_deep_or_shallow() {
    for zoom in [7, 9, 11] {
        for m in [-4_000.0, -600.0, -200.0, -30.0, -1.0] {
            assert_eq!(told(NORFOLK, zoom, m), 0.0, "{m} m at zoom {zoom}");
        }
    }
    let coast = |x, _| if x < 100 { 12.0 } else { -25.0 };
    let tile = Tile::read(tile_at(NORFOLK, 11).0, &picture(coast)).unwrap();
    assert_eq!(at(&tile, [50, 50]), Some(12.0));
    assert_eq!(at(&tile, [150, 50]), Some(0.0));
}

#[test]
fn land_below_the_sea_stays_where_it_is() {
    for (name, place, m) in [
        ("the Dead Sea", LatLon::new(31.5, 35.45), -425.0),
        ("Death Valley", LatLon::new(36.23, -116.77), -85.0),
        ("a polder", LatLon::new(52.31, 4.76), -4.0),
        ("the Caspian shore", LatLon::new(46.3, 48.0), -24.0),
        ("Turpan", LatLon::new(42.7, 89.2), -150.0),
    ] {
        for zoom in [7, 9, 11] {
            assert_eq!(told(place, zoom, m), m, "{name} at zoom {zoom}");
        }
    }
}

#[test]
fn the_sea_beside_low_land_is_the_sea_and_a_lake_there_lies_low() {
    let north_sea = LatLon::new(52.4, 4.3);
    assert_eq!(told(north_sea, 11, -22.0), 0.0);
    let dead_sea = LatLon::new(31.5, 35.45);
    assert_eq!(told(dead_sea, 11, -700.0), -440.0);
}

#[test]
fn a_hole_is_unknown_and_so_is_what_was_mixed_with_it() {
    let id = tile_at(COLORADO, 11).0;
    let holed = |x: u32, y: u32| match x.abs_diff(100).max(y.abs_diff(100)) {
        0..=5 => -32_768.0,
        6 => -9_000.0,
        _ => 3_000.0,
    };
    let tile = Tile::read(id, &picture(holed)).unwrap();
    for x in [100, 105, 106, 108] {
        assert_eq!(at(&tile, [x, 100]), None, "{x}");
    }
    assert_eq!(at(&tile, [112, 100]), Some(3_000.0));
    let nothing = Tile::read(id, &picture(|_, _| -32_768.0)).unwrap();
    assert_eq!(at(&nothing, [7, 7]), None);
}

/// Not of the depth of a sea that is not there.
#[test]
fn a_spot_in_the_mountains_is_mended_from_around_it() {
    let spot = |x, y| if (x, y) == (60, 60) { -900.0 } else { 3_000.0 };
    let tile = Tile::read(tile_at(COLORADO, 11).0, &picture(spot)).unwrap();
    assert_eq!(at(&tile, [60, 60]), Some(3_000.0));
}

#[test]
fn what_is_no_tile_is_refused() {
    let id = tile_at(COLORADO, 11).0;
    let whole = picture(|x, y| f64::from(x * y));
    assert!(Tile::read(id, &whole).is_ok());
    let half = whole.get(..whole.len() / 2).unwrap();
    for bytes in [half, b"", b"<html>", &picture_of(128, |_, _| 1.0)] {
        assert!(Tile::read(id, bytes).is_err());
    }
}
