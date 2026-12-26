// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! Which tiles are wanted around an aircraft, and which of them may speak for the ground near it.

#[cfg(test)]
mod tests;

use avionics_base::earth::{LatLon, METRES_PER_NM, wrap_180};
use sim_geo::Geodetic;
use sim_scenery::{MAX_MERCATOR_LAT_DEG, TileId, project_to_tile, tile_point_to_geodetic};

/// Rows and columns of a tile.
pub(crate) const PIXELS: u32 = 256;
/// Once around the Earth in the projection of the tiles, metres.
const AROUND_M: f64 = 40_075_016.686;
/// The finest tiles there are.
const FINEST: u8 = 15;

/// Within this distance of the aircraft only fine tiles answer, nautical miles: farther than an
/// alert looks ahead, two minutes at 300 knots.
const NEAR_NM: f64 = 10.0;
/// The widest cells of a tile that is fine, metres. An alert speaks of a hundred feet of clearance.
/// Cells of 80 metres lose some feet of a peak. Those of the next layer, of up to 320 metres,
/// lose hundreds of a sharp one, and show a ridge lower than it is.
const FINE_M: f64 = 80.0;

/// Tiles of one fineness.
struct Layer {
    /// The widest its cells may be, metres.
    cell_m: f64,
    /// How far they are wanted around the aircraft, nautical miles.
    reach_nm: f64,
}

/// The layers, the finest first. That one reaches farther than an answer near the aircraft
/// needs it, by two minutes of a fast aircraft or longer, in which the next tiles come.
const LAYERS: [Layer; 3] = [
    Layer {
        cell_m: FINE_M,
        reach_nm: 15.0,
    },
    Layer {
        cell_m: 320.0,
        reach_nm: 60.0,
    },
    Layer {
        cell_m: 1_280.0,
        reach_nm: 200.0,
    },
];

/// The width of a cell of the tiles at `zoom`, metres on the ground.
fn cell_m(zoom: u8, lat_deg: f64) -> f64 {
    AROUND_M * lat_deg.to_radians().cos() / (f64::from(PIXELS) * f64::from(zoom).exp2())
}

/// Whether tiles at `zoom` may tell the height at `at` for an aircraft at `aircraft`.
pub(crate) fn may_tell(zoom: u8, at: LatLon, aircraft: LatLon) -> bool {
    cell_m(zoom, at.lat_deg) <= FINE_M || at.distance_nm(aircraft) > NEAR_NM
}

/// The tiles wanted around an aircraft at `at`, in the order they are to come: the fine ones
/// first, and of each layer the nearest.
pub(crate) fn wanted(at: LatLon) -> Vec<TileId> {
    let around = LAYERS.iter().flat_map(|layer| {
        // Where a tile is widest within reach.
        let lat_deg = (at.lat_deg.abs() - layer.reach_nm / 60.0).max(0.0);
        let zoom = (0..=FINEST).find(|zoom| cell_m(*zoom, lat_deg) <= layer.cell_m);
        around(at, zoom.unwrap_or(FINEST), layer.reach_nm)
    });
    around.collect()
}

/// The tiles at `zoom` that reach to within `reach_nm` of `at`, the nearest first.
fn around(at: LatLon, zoom: u8, reach_nm: f64) -> Vec<TileId> {
    let limit = MAX_MERCATOR_LAT_DEG;
    let on_map = Geodetic::from_degrees(at.lat_deg.clamp(-limit, limit), at.lon_deg, 0.0);
    let Some(middle) = project_to_tile(&on_map, zoom) else {
        return Vec::new();
    };
    let count = 1_i64 << zoom;
    // Where a tile is smallest within reach.
    let lat_deg = (at.lat_deg.abs() + reach_nm / 60.0).min(limit);
    let tile_nm = cell_m(zoom, lat_deg) * f64::from(PIXELS) / METRES_PER_NM;
    let reach = (reach_nm / tile_nm).ceil() as i64;
    let [column, row] = [middle.tile.x, middle.tile.y].map(i64::from);
    // Around the whole Earth each column comes once.
    let columns = if 2 * reach + 1 >= count {
        0..count
    } else {
        column - reach..column + reach + 1
    };
    let rows = (row - reach).max(0)..(row + reach + 1).min(count);
    let mut found: Vec<(f64, TileId)> = rows
        .flat_map(|y| columns.clone().map(move |x| (x.rem_euclid(count), y)))
        .filter_map(|(x, y)| {
            let (x, y) = (u32::try_from(x).ok()?, u32::try_from(y).ok()?);
            let tile = TileId { zoom, x, y };
            let nm = distance_nm(at, tile)?;
            (nm <= reach_nm).then_some((nm, tile))
        })
        .collect();
    // On a border two tiles are as near. That one comes first which answers for the place.
    let is_other = |tile: TileId| tile != middle.tile;
    found.sort_by(|one, other| {
        let by_distance = one.0.total_cmp(&other.0);
        is_other(one.1).cmp(&is_other(other.1)).then(by_distance)
    });
    found.into_iter().map(|(_, tile)| tile).collect()
}

/// How far the nearest place of `tile` is from `at`, nautical miles.
pub(crate) fn distance_nm(at: LatLon, tile: TileId) -> Option<f64> {
    let [north_west, south_east] = corners(tile)?;
    let half = (south_east.lon_deg - north_west.lon_deg) / 2.0;
    let middle = north_west.lon_deg + half;
    let off = wrap_180(at.lon_deg - middle).clamp(-half, half);
    let nearest = LatLon::new(
        at.lat_deg.clamp(south_east.lat_deg, north_west.lat_deg),
        middle + off,
    );
    Some(at.distance_nm(nearest))
}

/// The north-western and the south-eastern corner of `tile`.
pub(crate) fn corners(tile: TileId) -> Option<[LatLon; 2]> {
    let corner = |part| {
        let place = tile_point_to_geodetic(tile, part, part)?;
        Some(LatLon::new(place.lat_deg(), place.lon_rad.to_degrees()))
    };
    Some([corner(0.0)?, corner(1.0)?])
}
