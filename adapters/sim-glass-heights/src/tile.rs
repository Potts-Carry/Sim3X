// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! One tile as heights of the ground: without the bottom of the sea, and with its holes left open.

#[cfg(test)]
mod tests;

use sim_scenery::{SceneryError, TerrariumTile, TileId, tile_point_to_geodetic};

use avionics_base::earth::LatLon;

use crate::layers::{PIXELS, corners};
use crate::lowland::{self, Lowland};

/// How a picture begins, and where it has its width and height.
const PNG: &[u8] = b"\x89PNG\r\n\x1a\n";
const SIZE_AT: std::ops::Range<usize> = 16..24;
/// The heights the Earth has, metres, the bottom of the sea included. Others are holes.
const EARTH_M: std::ops::RangeInclusive<f64> = -11_500.0..=9_500.0;
/// So many pixels around a hole have been mixed with it when the tile was made.
const FRINGE: u32 = 3;
/// Water is wider than so many pixels of the 25 around one. What is as deep and smaller is a spot.
const SPOT: usize = 4;

/// Why bytes are no tile.
#[derive(Debug, thiserror::Error)]
pub(crate) enum TileError {
    #[error("no picture of {PIXELS} by {PIXELS} pixels")]
    Size,
    #[error(transparent)]
    Damaged(#[from] SceneryError),
}

/// The heights of a tile, metres above mean sea level. Where one is not known it is not a
/// number, and so is all that is worked out with it.
#[derive(Debug)]
pub(crate) struct Tile(TerrariumTile);

impl Tile {
    /// Reads the picture of the tile `id`.
    pub(crate) fn read(id: TileId, png: &[u8]) -> Result<Self, TileError> {
        let size = [PIXELS.to_be_bytes(); 2].concat();
        // Before it is unpacked: a small file can hold a vast picture.
        if !png.starts_with(PNG) || png.get(SIZE_AT) != Some(size.as_slice()) {
            return Err(TileError::Size);
        }
        let raw = TerrariumTile::from_png_bytes(png)?;
        let mut mended = raw.clone();
        mended.sanitize_nodata(id.zoom);
        let survey = Survey {
            id,
            holes: holes(&raw),
            regions: corners(id).map(lowland::within).unwrap_or_default(),
            raw,
            mended,
        };
        let heights = pixels().map(|(x, y)| survey.height_m(x, y).unwrap_or(f64::NAN));
        let heights = TerrariumTile::from_heights(PIXELS, PIXELS, heights.collect())?;
        Ok(Self(heights))
    }

    /// The height at the part `u` of the way from west to east and `v` from north to south.
    pub(crate) fn height_m(&self, u: f64, v: f64) -> Option<f64> {
        self.0.sample_bilinear(u, v).filter(|m| m.is_finite())
    }
}

fn pixels() -> impl Iterator<Item = (u32, u32)> {
    (0..PIXELS).flat_map(|y| (0..PIXELS).map(move |x| (x, y)))
}

/// The pixels up to `far` from one, itself included.
fn beside(x: u32, y: u32, far: u32) -> impl Iterator<Item = (u32, u32)> {
    let span = move |at: u32| at.saturating_sub(far)..(at + far + 1).min(PIXELS);
    span(y).flat_map(move |y| span(x).map(move |x| (x, y)))
}

const fn place(x: u32, y: u32) -> usize {
    y as usize * PIXELS as usize + x as usize
}

/// Which pixels are holes or were mixed with one; none when there is no hole.
fn holes(raw: &TerrariumTile) -> Vec<bool> {
    let mut holes = Vec::new();
    for (x, y) in pixels() {
        if raw.texel(x, y).is_some_and(|m| EARTH_M.contains(&m)) {
            continue;
        }
        holes.resize(place(0, PIXELS), false);
        for (x, y) in beside(x, y, FRINGE) {
            if let Some(hole) = holes.get_mut(place(x, y)) {
                *hole = true;
            }
        }
    }
    holes
}

/// A tile while it is judged.
struct Survey {
    id: TileId,
    /// As it was published.
    raw: TerrariumTile,
    /// With the spikes mended that its making left along the coasts, and with its holes filled in,
    /// which are not to be believed.
    mended: TerrariumTile,
    holes: Vec<bool>,
    /// The land below sea level it reaches into.
    regions: Vec<&'static Lowland>,
}

impl Survey {
    /// The height of the ground, or of the water over it.
    fn height_m(&self, x: u32, y: u32) -> Option<f64> {
        if self.holes.get(place(x, y)) == Some(&true) {
            return None;
        }
        let (raw, mended) = (self.raw.texel(x, y)?, self.mended.texel(x, y)?);
        if raw >= 0.0 {
            return Some(mended);
        }
        let (lowest_m, surface_m) = self.lowest_m(x, y);
        if raw >= lowest_m {
            return Some(mended.max(lowest_m));
        }
        // A few pixels far below all around them are no sea.
        let is_deep = |(x, y): &(u32, u32)| self.raw.texel(*x, *y).is_some_and(|m| m < lowest_m);
        let is_spot = mended != raw && beside(x, y, 2).filter(is_deep).count() <= SPOT;
        Some(if is_spot {
            mended.max(surface_m)
        } else {
            surface_m
        })
    }

    fn lowest_m(&self, x: u32, y: u32) -> (f64, f64) {
        if self.regions.is_empty() {
            return (0.0, 0.0);
        }
        let part = |pixel: u32| (f64::from(pixel) + 0.5) / f64::from(PIXELS);
        tile_point_to_geodetic(self.id, part(x), part(y)).map_or((0.0, 0.0), |at| {
            let at = LatLon::new(at.lat_deg(), at.lon_rad.to_degrees());
            lowland::lowest_m(&self.regions, at)
        })
    }
}
