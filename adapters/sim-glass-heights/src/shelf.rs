// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The tiles at hand, where one thread puts them and any other reads them without waiting.

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, PoisonError, RwLock, TryLockError};

use avionics_base::earth::LatLon;
use sim_geo::Geodetic;
use sim_scenery::{TileId, project_to_tile};

use crate::layers::may_tell;
use crate::tile::Tile;

/// The tiles at hand.
#[derive(Debug, Default)]
pub(crate) struct Tiles {
    /// The zooms there are tiles of, the finest first.
    zooms: Vec<u8>,
    by_id: HashMap<TileId, Arc<Tile>>,
}

impl Tiles {
    pub(crate) fn new(by_id: HashMap<TileId, Arc<Tile>>) -> Self {
        let mut zooms: Vec<u8> = by_id.keys().map(|id| id.zoom).collect();
        zooms.sort_unstable_by(|one, other| other.cmp(one));
        zooms.dedup();
        Self { zooms, by_id }
    }

    #[cfg(test)]
    pub(crate) fn count(&self) -> usize {
        self.by_id.len()
    }

    /// The height at `at`, metres, by the finest tile that knows it, and near the `aircraft` by a
    /// fine one alone.
    pub(crate) fn height_m(&self, at: LatLon, aircraft: LatLon) -> Option<f64> {
        let place = Geodetic::from_degrees(at.lat_deg, at.lon_deg, 0.0);
        self.zooms
            .iter()
            .filter(|zoom| may_tell(**zoom, at, aircraft))
            .find_map(|zoom| {
                let point = project_to_tile(&place, *zoom)?;
                self.by_id.get(&point.tile)?.height_m(point.u, point.v)
            })
    }
}

/// Holds the tiles in one of two places. New ones are put into the other, which nobody reads,
/// and only then does it count: a reader finds the one that counts free.
#[derive(Debug, Default)]
pub(crate) struct Shelf {
    places: [RwLock<Tiles>; 2],
    counts: AtomicUsize,
}

impl Shelf {
    /// Puts `tiles` in the place of those before. Only one thread may do this. It waits for
    /// readers that are still at tiles from before the last ones.
    pub(crate) fn put_blocking(&self, tiles: Tiles) {
        let other = self.counts.load(Ordering::Relaxed) ^ 1;
        if let Some(place) = self.places.get(other) {
            *place.write().unwrap_or_else(PoisonError::into_inner) = tiles;
            self.counts.store(other, Ordering::Release);
        }
    }

    /// Has `look` see the tiles. This never waits. A place is only taken when the reader was held
    /// up between two steps while new tiles came twice; the other place counts then.
    pub(crate) fn read<T>(&self, look: impl Fn(&Tiles) -> Option<T>) -> Option<T> {
        for _ in 0..8 {
            let place = self.places.get(self.counts.load(Ordering::Acquire))?;
            match place.try_read() {
                Ok(tiles) => return look(&tiles),
                Err(TryLockError::Poisoned(tiles)) => return look(&tiles.into_inner()),
                Err(TryLockError::WouldBlock) => std::hint::spin_loop(),
            }
        }
        None
    }
}
