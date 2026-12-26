// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The heights as a host has them.

use std::io;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::thread::{self, Thread};

use avionics_base::earth::{FEET_PER_METRE, LatLon};

use crate::Fetch;
use crate::shelf::Shelf;
use crate::store::Store;
use crate::worker::{Pace, Worker};

/// Whose data it is, for whoever sees the heights.
const CREDIT: &str = "Terrain: Mapzen / AWS terrain tiles, from the sources listed at \
                      https://github.com/tilezen/joerd/blob/master/docs/attribution.md";
/// So many parts of a degree is a place told to: 360 feet or less.
const PARTS: f64 = 1_000.0;
/// No place, where the aircraft is while nobody has said.
const NOWHERE: u64 = u64::MAX;

/// What the host and the thread that fetches share.
#[derive(Debug)]
pub(crate) struct Shared {
    /// Where the aircraft is, in one number so that it is never half of an older place.
    at: AtomicU64,
    pub(crate) shelf: Shelf,
    pub(crate) is_over: AtomicBool,
}

impl Shared {
    /// Where the aircraft is.
    pub(crate) fn at(&self) -> Option<LatLon> {
        let at = self.at.load(Ordering::Acquire);
        let part = |part: u64| (part & u64::from(u32::MAX)) as f64 / PARTS;
        (at != NOWHERE).then(|| LatLon::new(part(at >> 32) - 90.0, part(at) - 180.0))
    }
}

/// The heights of the ground around an aircraft, above mean sea level.
///
/// A thread fetches them until this is dropped. It does not hold up whoever drops it: a
/// request that is under way ends by itself.
#[derive(Debug)]
pub struct Heights {
    shared: Arc<Shared>,
    worker: Thread,
}

impl Heights {
    /// Keeps tiles in `folder`, which is for them alone, up to 256 MiB, and gets those that are
    /// missing with `fetch`. Without it nothing is asked of the network, and only what is in
    /// the folder is known. Nothing is fetched before [`look_around`](Self::look_around).
    ///
    /// # Errors
    ///
    /// When the thread cannot be started. A folder that cannot be used is no error: what is
    /// fetched is then not kept.
    pub fn open(folder: impl Into<PathBuf>, fetch: Option<Box<dyn Fetch>>) -> io::Result<Self> {
        Self::at_pace(folder.into(), fetch, Pace::DEFAULT)
    }

    pub(crate) fn at_pace(
        folder: PathBuf,
        fetch: Option<Box<dyn Fetch>>,
        pace: Pace,
    ) -> io::Result<Self> {
        let shared = Arc::new(Shared {
            at: AtomicU64::new(NOWHERE),
            shelf: Shelf::default(),
            is_over: AtomicBool::new(false),
        });
        let theirs = Arc::clone(&shared);
        let run = move || Worker::new(theirs, Store::open_blocking(folder), fetch, pace).run();
        let thread = thread::Builder::new().name("terrain heights".into());
        let worker = thread.spawn(run)?.thread().clone();
        Ok(Self { shared, worker })
    }

    /// Says that the aircraft is at `at`, and has the ground around it fetched. It may be any
    /// distance from the last place. This does not wait, and costs next to nothing while
    /// the aircraft has hardly moved. What is no place on Earth is passed over.
    pub fn look_around(&self, at: LatLon) {
        if !at.is_on_earth() {
            return;
        }
        let part = |deg: f64| (deg * PARTS).round() as u64;
        let at = (part(at.lat_deg + 90.0) << 32) | part(at.lon_deg + 180.0);
        if self.shared.at.swap(at, Ordering::AcqRel) != at {
            self.worker.unpark();
        }
    }

    /// The height of the ground, or of the water, at `at` above mean sea level, feet. `None`
    /// where it is not known, or near the aircraft not finely enough for an alert. This reads
    /// memory, and never waits.
    #[must_use]
    pub fn height_msl_ft(&self, at: LatLon) -> Option<f64> {
        let aircraft = self.shared.at()?;
        if !at.is_on_earth() {
            return None;
        }
        let height_m = self.shared.shelf.read(|tiles| tiles.height_m(at, aircraft));
        height_m.map(|m| m * FEET_PER_METRE)
    }

    /// How many tiles are in memory.
    #[cfg(test)]
    pub(crate) fn held(&self) -> usize {
        let count = self.shared.shelf.read(|tiles| Some(tiles.count()));
        count.unwrap_or_default()
    }

    /// Whose data it is, to be shown or logged wherever the heights are used.
    #[must_use]
    pub const fn credit(&self) -> &'static str {
        CREDIT
    }
}

impl Drop for Heights {
    fn drop(&mut self) {
        self.shared.is_over.store(true, Ordering::Release);
        self.worker.unpark();
    }
}
