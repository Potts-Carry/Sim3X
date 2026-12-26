// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The tiles on disk, so that each is fetched once and not on every flight.

#[cfg(test)]
mod tests;

use std::ffi::OsStr;
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use sim_scenery::TileId;
use tracing::warn;

use crate::fetch::MOST_BYTES;

/// How much is kept, bytes.
const MOST_KEPT: u64 = 256 * 1024 * 1024;
/// A tile that is used counts as new again after this long.
const STILL_NEW: Duration = Duration::from_secs(24 * 3_600);
/// How the names of the files end, and of those that are being written.
const KEPT: &str = "terrarium.png";
const WRITTEN: &str = "terrarium.part";

/// A folder with tiles. Nothing else in it is touched.
#[derive(Debug)]
pub(crate) struct Store {
    folder: PathBuf,
    /// How much is in it and how much may be, bytes.
    bytes: u64,
    most: u64,
    /// Something could not be written, and the log says so.
    is_full: bool,
}

impl Store {
    /// The tiles in `folder`, which is made if there is none.
    pub(crate) fn open_blocking(folder: PathBuf) -> Self {
        Self::with_most_blocking(folder, MOST_KEPT)
    }

    fn with_most_blocking(folder: PathBuf, most: u64) -> Self {
        let mut store = Self {
            folder,
            bytes: 0,
            most,
            is_full: false,
        };
        if let Err(error) = fs::create_dir_all(&store.folder) {
            store.regret(&error);
        }
        store.clear_blocking();
        store
    }

    fn path(&self, id: TileId, ending: &str) -> PathBuf {
        let TileId { zoom, x, y } = id;
        self.folder.join(format!("{zoom}-{x}-{y}.{ending}"))
    }

    /// The tile `id`, if it is here.
    pub(crate) fn read_blocking(&self, id: TileId) -> Option<Vec<u8>> {
        let path = self.path(id, KEPT);
        let about = fs::metadata(&path).ok()?;
        if about.len() > MOST_BYTES as u64 {
            return None;
        }
        let bytes = fs::read(&path).ok()?;
        let age = about.modified().ok().and_then(|at| at.elapsed().ok());
        if age.is_some_and(|age| age > STILL_NEW) {
            // Where that is not allowed it only goes sooner.
            let file = File::options().write(true).open(&path);
            file.and_then(|file| file.set_modified(SystemTime::now()))
                .ok();
        }
        Some(bytes)
    }

    /// Keeps `bytes` as the tile `id`. A file is whole or not there.
    pub(crate) fn keep_blocking(&mut self, id: TileId, bytes: &[u8]) {
        let ending = format!("{}.{WRITTEN}", std::process::id());
        let written = self.path(id, &ending);
        let kept = fs::write(&written, bytes)
            .and_then(|()| fs::rename(&written, self.path(id, KEPT)))
            .inspect_err(|_| {
                fs::remove_file(&written).ok();
            });
        match kept {
            Ok(()) => self.is_full = false,
            Err(error) => return self.regret(&error),
        }
        self.bytes = self.bytes.saturating_add(bytes.len() as u64);
        if self.bytes > self.most {
            self.clear_blocking();
        }
    }

    /// Counts what is here. When it is too much, those go that were not used for longest, until a
    /// quarter of the room is free.
    fn clear_blocking(&mut self) {
        let mut tiles = tiles_blocking(&self.folder);
        self.bytes = tiles.iter().map(|tile| tile.bytes).sum();
        if self.bytes <= self.most {
            return;
        }
        tiles.sort_by_key(|tile| tile.used);
        for tile in tiles {
            if self.bytes <= self.most / 4 * 3 {
                break;
            }
            if fs::remove_file(&tile.path).is_ok() {
                self.bytes = self.bytes.saturating_sub(tile.bytes);
            }
        }
    }

    fn regret(&mut self, error: &io::Error) {
        if !self.is_full {
            let folder = self.folder.display();
            warn!(%error, %folder, "terrain tiles cannot be kept, and are fetched again next time");
        }
        self.is_full = true;
    }
}

/// A file of ours.
struct Kept {
    path: PathBuf,
    bytes: u64,
    used: SystemTime,
}

/// The files of ours in `folder`, with those that were left half written.
fn tiles_blocking(folder: &Path) -> Vec<Kept> {
    let is_ours = |name: &OsStr| {
        let name = name.to_str();
        name.is_some_and(|name| [KEPT, WRITTEN].iter().any(|ending| name.ends_with(ending)))
    };
    let entries = fs::read_dir(folder).into_iter().flatten().flatten();
    let ours = entries.filter(|entry| is_ours(&entry.file_name()));
    ours.filter_map(|entry| {
        let about = entry.metadata().ok().filter(fs::Metadata::is_file)?;
        Some(Kept {
            path: entry.path(),
            bytes: about.len(),
            used: about.modified().ok()?,
        })
    })
    .collect()
}
