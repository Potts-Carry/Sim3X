// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
use super::*;
use crate::worker::MOST_HELD;

fn at_latitudes() -> impl Iterator<Item = LatLon> {
    (-172..=172).map(|half| LatLon::new(f64::from(half) / 2.0, 13.3 + f64::from(half)))
}

/// Whoever flies on keeps some of what was wanted before.
#[test]
fn no_more_is_wanted_than_there_is_room_for() {
    let most = at_latitudes().map(|at| wanted(at).len()).max();
    assert!(
        most.is_some_and(|most| most <= MOST_HELD * 2 / 3),
        "{most:?}"
    );
}

#[test]
fn fine_tiles_are_wanted_for_all_the_ground_near_the_aircraft() {
    for at in at_latitudes().filter(|at| at.lat_deg.abs() < 84.5) {
        let wanted = wanted(at);
        for nm in [0.0, 4.0, 9.9, 14.0] {
            for course in 0..12 {
                let there = at.moved(f64::from(course) * 30.0, nm);
                let place = Geodetic::from_degrees(there.lat_deg, there.lon_deg, 0.0);
                let known = wanted.iter().any(|tile| {
                    cell_m(tile.zoom, there.lat_deg) <= FINE_M
                        && project_to_tile(&place, tile.zoom).is_some_and(|on| on.tile == *tile)
                });
                assert!(known, "{nm} nm from {at:?}");
            }
        }
    }
}

#[test]
fn coarse_tiles_reach_two_hundred_miles() {
    for at in at_latitudes().filter(|at| at.lat_deg.abs() < 81.0) {
        let wanted = wanted(at);
        for course in 0..12 {
            let there = at.moved(f64::from(course) * 30.0, 195.0);
            let place = Geodetic::from_degrees(there.lat_deg, there.lon_deg, 0.0);
            let on = |tile: &TileId| project_to_tile(&place, tile.zoom).map(|on| on.tile);
            assert!(wanted.iter().any(|tile| on(tile) == Some(*tile)), "{at:?}");
        }
    }
}

#[test]
fn the_ground_beneath_comes_first_and_no_tile_twice() {
    for at in at_latitudes().filter(|at| at.lat_deg.abs() < 85.0) {
        let wanted = wanted(at);
        let place = Geodetic::from_degrees(at.lat_deg, at.lon_deg, 0.0);
        let first = *wanted.first().unwrap();
        assert_eq!(project_to_tile(&place, first.zoom).unwrap().tile, first);
        let mut different = wanted.clone();
        different.sort_unstable();
        different.dedup();
        assert_eq!(different.len(), wanted.len());
        assert!(wanted.iter().all(TileId::is_valid));
    }
}
