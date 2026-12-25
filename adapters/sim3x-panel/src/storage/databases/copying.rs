//! Copying one database from the card.

use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use sim3x_avionics::suite::updates::UpdateOutcome;
use sim3x_navdata::DatabaseFile;
use tracing::{info, warn};

use super::{StorageError, at, regret, shelf};

/// How much is copied at a time, bytes.
const PIECE: usize = 1 << 20;

/// Copies `database` from the `card` to a folder in `own`, telling how much is `copied`,
/// percent, and gives the folder. One that is not whole is not kept.
pub(super) fn install_blocking(
    database: DatabaseFile,
    card: &Path,
    own: &Path,
    copied: impl Fn(u8),
) -> Result<PathBuf, UpdateOutcome> {
    let unproven = shelf::unproven_blocking(own).map_err(not_stored)?;
    let installed = copy_blocking(database, card, &unproven, copied)
        .and_then(|()| shelf::proven_blocking(own, &unproven).map_err(not_stored));
    if installed.is_err()
        && let Err(error) = shelf::clear_blocking(&unproven)
    {
        regret(&error, "a copy of a database is left over");
    }
    installed
}

fn copy_blocking(
    database: DatabaseFile,
    card: &Path,
    folder: &Path,
    copied: impl Fn(u8),
) -> Result<(), UpdateOutcome> {
    let files = database.files_blocking(card);
    let mut progress = Progress::of_blocking(&files, copied)?;
    for (from, name) in &files {
        progress.copy_blocking(from, &folder.join(name))?;
    }
    let edition = database.check_blocking(folder).map_err(|error| {
        let error = &error as &dyn std::error::Error;
        warn!(error, "a database on the card is refused");
        UpdateOutcome::Damaged
    })?;
    info!(
        coverage = edition.coverage,
        cycle = edition.cycle,
        effective = edition.effective,
        "a database is installed from the card"
    );
    Ok(())
}

/// How far the copy of some files is.
struct Progress<F> {
    done: u64,
    whole: u64,
    told: u8,
    copied: F,
}

impl<F: Fn(u8)> Progress<F> {
    fn of_blocking(files: &[(PathBuf, String)], copied: F) -> Result<Self, UpdateOutcome> {
        let sizes = files.iter().map(|(path, _)| {
            let size = std::fs::metadata(path).map(|file| file.len());
            size.map_err(at(path)).map_err(not_read)
        });
        Ok(Self {
            done: 0,
            whole: sizes.sum::<Result<u64, UpdateOutcome>>()?.max(1),
            told: 0,
            copied,
        })
    }

    /// Copies a file, and waits until it is on the disk.
    fn copy_blocking(&mut self, from: &Path, to: &Path) -> Result<(), UpdateOutcome> {
        let failed = |source| not_stored(at(to)(source));
        let mut source = File::open(from).map_err(at(from)).map_err(not_read)?;
        let mut target = File::create(to).map_err(failed)?;
        let mut piece = vec![0; PIECE];
        loop {
            let read = source.read(&mut piece).map_err(at(from));
            let read = read.map_err(not_read)?;
            if read == 0 {
                break;
            }
            let piece = piece.get(..read).unwrap_or_default();
            target.write_all(piece).map_err(failed)?;
            self.go_on(read as u64);
        }
        target.sync_all().map_err(failed)
    }

    fn go_on(&mut self, bytes: u64) {
        self.done = self.done.saturating_add(bytes);
        let percent = self.done.saturating_mul(100) / self.whole;
        let percent = u8::try_from(percent.min(100)).unwrap_or(100);
        if percent != self.told {
            self.told = percent;
            (self.copied)(percent);
        }
    }
}

fn not_read(error: StorageError) -> UpdateOutcome {
    regret(&error, "a database on the card cannot be read");
    UpdateOutcome::CardFault
}

fn not_stored(error: StorageError) -> UpdateOutcome {
    regret(&error, "a database cannot be stored");
    UpdateOutcome::StorageFault
}
