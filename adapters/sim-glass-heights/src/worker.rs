// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The thread that brings the tiles, from the disk or over the network, one at a time.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::thread;
use std::time::{Duration, Instant};

use avionics_base::earth::LatLon;
use sim_scenery::TileId;
use tracing::{debug, info, warn};

use crate::Fetch;
use crate::heights::Shared;
use crate::layers::{distance_nm, wanted};
use crate::shelf::Tiles;
use crate::store::Store;
use crate::tile::Tile;

/// The tiles of the maps, by zoom, column and row.
const SERVER: &str = "https://s3.amazonaws.com/elevation-tiles-prod/terrarium";
/// So many tiles are held at once, of 256 KiB each. No more than two thirds are ever wanted.
pub(crate) const MOST_HELD: usize = 160;
/// Of so many tiles that did not come it is known why; then only of those that are wanted.
const MOST_KNOWN: usize = 4_096;

/// How long to wait after failures: at first, and at most. It is twice as long after each.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Wait {
    pub(crate) first: Duration,
    pub(crate) most: Duration,
}

impl Wait {
    pub(crate) fn after(self, failures: u32) -> Duration {
        let doubled = 2_u32.saturating_pow(failures.saturating_sub(1));
        self.first.saturating_mul(doubled).min(self.most)
    }
}

/// How often is asked again.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Pace {
    /// For a tile that did not come. Meanwhile others are asked for.
    pub(crate) tile: Wait,
    /// For any, after failures with no success between them.
    pub(crate) server: Wait,
}

impl Pace {
    pub(crate) const DEFAULT: Self = Self {
        tile: Wait {
            first: Duration::from_secs(60),
            most: Duration::from_secs(3_600),
        },
        server: Wait {
            first: Duration::from_secs(5),
            most: Duration::from_secs(600),
        },
    };
}

/// Why a tile is not at hand.
#[derive(Debug, Clone, Copy)]
enum Lack {
    /// It is not on the disk.
    Unkept,
    /// It did not come so many times, and is asked for again then.
    Failed(u32, Instant),
    /// The server has none.
    Absent,
}

/// What to do next.
enum Job {
    /// Look for a tile on the disk.
    Read(TileId),
    /// Ask the server for it.
    Fetch(TileId),
    /// Nothing before then, or before the aircraft moves.
    Wait(Option<Instant>),
}

/// The thread's own.
pub(crate) struct Worker {
    shared: Arc<Shared>,
    store: Store,
    fetch: Option<Box<dyn Fetch>>,
    pace: Pace,
    held: HashMap<TileId, Arc<Tile>>,
    lacks: HashMap<TileId, Lack>,
    /// Failures since the last success, and until when nothing is asked for.
    failures: u32,
    rests_until: Option<Instant>,
}

impl Worker {
    pub(crate) fn new(
        shared: Arc<Shared>,
        store: Store,
        fetch: Option<Box<dyn Fetch>>,
        pace: Pace,
    ) -> Self {
        Self {
            shared,
            store,
            fetch,
            pace,
            held: HashMap::new(),
            lacks: HashMap::new(),
            failures: 0,
            rests_until: None,
        }
    }

    /// Brings tiles until it is over. Where the aircraft is counts anew before each.
    pub(crate) fn run(mut self) {
        while !self.shared.is_over.load(Ordering::Acquire) {
            let Some(at) = self.shared.at() else {
                thread::park();
                continue;
            };
            let wanted = wanted(at);
            let now = Instant::now();
            let brought = match self.next(&wanted, now) {
                Job::Read(id) => self.read_blocking(id),
                Job::Fetch(id) => self.fetch_blocking(id),
                Job::Wait(Some(until)) => {
                    thread::park_timeout(until.saturating_duration_since(now));
                    continue;
                }
                Job::Wait(None) => {
                    thread::park();
                    continue;
                }
            };
            if let Some((id, tile)) = brought {
                self.held.insert(id, Arc::new(tile));
                self.make_room(at, &wanted);
                self.shared
                    .shelf
                    .put_blocking(Tiles::new(self.held.clone()));
            }
        }
    }

    fn next(&self, wanted: &[TileId], now: Instant) -> Job {
        let mut soonest: Option<Instant> = None;
        for id in wanted.iter().filter(|id| !self.held.contains_key(id)) {
            let ready = match self.lacks.get(id) {
                None => return Job::Read(*id),
                Some(Lack::Absent) => continue,
                Some(Lack::Unkept) => None,
                Some(Lack::Failed(_, until)) => Some(*until),
            };
            if self.fetch.is_none() {
                continue;
            }
            match ready.max(self.rests_until).filter(|until| *until > now) {
                None => return Job::Fetch(*id),
                Some(until) => soonest = Some(soonest.map_or(until, |at| at.min(until))),
            }
        }
        Job::Wait(soonest)
    }

    fn read_blocking(&mut self, id: TileId) -> Option<(TileId, Tile)> {
        let bytes = self.store.read_blocking(id);
        let read = bytes.map(|bytes| Tile::read(id, &bytes));
        match read {
            Some(Ok(tile)) => return Some((id, tile)),
            // The next one takes its place.
            Some(Err(error)) => debug!(?id, %error, "a terrain tile on the disk is damaged"),
            None => {}
        }
        self.lacks.insert(id, Lack::Unkept);
        None
    }

    fn fetch_blocking(&mut self, id: TileId) -> Option<(TileId, Tile)> {
        let TileId { zoom, x, y } = id;
        let address = format!("{SERVER}/{zoom}/{x}/{y}.png");
        let bytes = match self.fetch.as_mut()?.fetch_blocking(&address) {
            Ok(Some(bytes)) => bytes,
            Ok(None) => {
                debug!(?id, "the server has no such terrain tile");
                self.lacks.insert(id, Lack::Absent);
                self.is_well();
                return None;
            }
            Err(error) => {
                self.fail(id, &error);
                return None;
            }
        };
        match Tile::read(id, &bytes) {
            Ok(tile) => {
                self.store.keep_blocking(id, &bytes);
                self.lacks.remove(&id);
                self.is_well();
                Some((id, tile))
            }
            Err(error) => {
                self.fail(id, &error);
                None
            }
        }
    }

    fn is_well(&mut self) {
        if self.failures > 0 {
            info!("terrain tiles come again");
        }
        self.failures = 0;
        self.rests_until = None;
    }

    fn fail(&mut self, id: TileId, error: &(dyn std::error::Error + 'static)) {
        if self.failures == 0 {
            warn!(
                error,
                "a terrain tile did not come: it is tried again later"
            );
        } else {
            debug!(?id, error, "a terrain tile did not come");
        }
        let now = Instant::now();
        let before = match self.lacks.get(&id) {
            Some(Lack::Failed(times, _)) => *times,
            _ => 0,
        };
        let times = before.saturating_add(1);
        let until = now + self.pace.tile.after(times);
        self.lacks.insert(id, Lack::Failed(times, until));
        self.failures = self.failures.saturating_add(1);
        self.rests_until = Some(now + self.pace.server.after(self.failures));
    }

    /// Lets go of what is too much and not wanted, the farthest first.
    fn make_room(&mut self, at: LatLon, wanted: &[TileId]) {
        if self.lacks.len() > MOST_KNOWN {
            self.lacks.retain(|id, _| wanted.contains(id));
        }
        let over = self.held.len().saturating_sub(MOST_HELD);
        if over == 0 {
            return;
        }
        let spare = self.held.keys().filter(|id| !wanted.contains(id));
        let mut spare: Vec<(f64, TileId)> = spare
            .map(|id| (distance_nm(at, *id).unwrap_or(f64::INFINITY), *id))
            .collect();
        spare.sort_by(|one, other| other.0.total_cmp(&one.0));
        for (_, id) in spare.into_iter().take(over) {
            self.held.remove(&id);
        }
    }
}
