//! Installing databases from the card.
//!
//! The unit has a folder of its own for them, in which each has a folder by itself. A database
//! is copied to a folder that is not among these, read as a whole, and only then does the
//! folder get its name. So whenever the power or the card goes, the unit has the one database
//! or the other, and what it flies with stays as it is until it starts again. Copying and
//! reading take long, so a thread does them.

mod copying;
mod shelf;
#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::{Duration, SystemTime};

use sim3x_avionics::suite::updates::{DatabaseCommand, DatabaseSlot, UpdateOutcome, Updates};
use sim3x_navdata::DatabaseFile;
use tracing::warn;
use web_time::Instant;

use super::{StorageError, at, regret};

/// How often the folder is looked through, for a person may put files in it.
const LOOKED_THROUGH: Duration = Duration::from_secs(2);

/// The names, the sizes and the times of the files on the card: databases are read again only
/// when these change.
type Listing = Vec<(String, u64, Option<SystemTime>)>;

/// What a thread tells of its work.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Told {
    /// It has looked through the card.
    Found(DatabaseSlot),
    /// So many percent are copied.
    Copied(u8),
    /// It has installed a database in this folder, or not.
    Ended(Result<PathBuf, UpdateOutcome>),
}

/// What a thread does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Work {
    Looking,
    Installing,
}

/// The databases on the card, and the folder of those that were installed.
#[derive(Debug)]
pub(super) struct Databases {
    card: PathBuf,
    /// Where databases are installed; none when the host has not said where it finds those
    /// it flies with, or nothing can be written there.
    own: Option<PathBuf>,
    /// The folders the databases aboard are in, the unit's own first.
    aboard: Vec<PathBuf>,
    looked: Option<Instant>,
    listing: Option<Listing>,
    /// What was in the slot when it was last looked through.
    slot: Option<DatabaseSlot>,
    work: Option<(Work, Receiver<Told>)>,
}

impl Databases {
    pub(super) const fn new(card: PathBuf) -> Self {
        Self {
            card,
            own: None,
            aboard: Vec::new(),
            looked: None,
            listing: None,
            slot: None,
            work: None,
        }
    }

    /// Installs databases in the folder `own`, which comes before `directories`. Gives all
    /// the folders there are databases in.
    pub(super) fn install_in_blocking(
        &mut self,
        own: &Path,
        directories: Vec<PathBuf>,
    ) -> Vec<PathBuf> {
        // What is known of the card was compared with what was aboard before.
        *self = Self::new(std::mem::take(&mut self.card));
        self.aboard = match shelf::installed_blocking(own, &directories) {
            Ok(installed) => {
                self.own = Some(own.to_owned());
                installed.into_iter().chain(directories).collect()
            }
            Err(error) => {
                regret(&error, "databases cannot be installed");
                directories
            }
        };
        self.aboard.clone()
    }

    /// Goes on for avionics that know of `updates`. What it returns is for them to do.
    pub(super) fn step_blocking(&mut self, updates: &Updates) -> Option<DatabaseCommand> {
        if self.work.is_some() {
            return self.hear();
        }
        if let Some(file) = updates.wanted() {
            return self.install(file);
        }
        self.look_blocking();
        let slot = self.slot.as_ref()?;
        (*slot != updates.slot).then(|| DatabaseCommand::Slot(slot.clone()))
    }

    /// Takes what the thread at work has told: of its progress only the last.
    fn hear(&mut self) -> Option<DatabaseCommand> {
        let mut progress = None;
        while let Some((work, told)) = &self.work {
            match told.try_recv() {
                Ok(Told::Copied(percent)) => progress = Some(DatabaseCommand::Copied(percent)),
                Ok(told) => return self.take(told),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    let lost = *work == Work::Installing;
                    self.work = None;
                    return lost.then_some(DatabaseCommand::Ended(UpdateOutcome::StorageFault));
                }
            }
        }
        progress
    }

    fn take(&mut self, told: Told) -> Option<DatabaseCommand> {
        match told {
            Told::Copied(percent) => Some(DatabaseCommand::Copied(percent)),
            Told::Ended(installed) => {
                self.work = None;
                // The card is compared anew with what is aboard now.
                self.listing = None;
                self.looked = None;
                let outcome = match installed {
                    Ok(folder) => {
                        self.aboard.insert(0, folder);
                        UpdateOutcome::Installed
                    }
                    Err(outcome) => outcome,
                };
                Some(DatabaseCommand::Ended(outcome))
            }
            Told::Found(slot) => {
                self.work = None;
                self.slot = Some(slot);
                None
            }
        }
    }

    fn look_blocking(&mut self) {
        let since = self.looked.map(|looked| looked.elapsed());
        if since.is_some_and(|since| since < LOOKED_THROUGH) {
            return;
        }
        self.looked = Some(Instant::now());
        let Some(listing) = listed_blocking(&self.card) else {
            self.listing = None;
            self.slot = Some(DatabaseSlot::Empty);
            return;
        };
        if self.own.is_none() {
            self.slot = Some(DatabaseSlot::Fixed);
            return;
        }
        if self.listing.as_ref() == Some(&listing) {
            return;
        }
        self.listing = Some(listing);
        let (card, aboard) = (self.card.clone(), self.aboard.clone());
        self.begin(Work::Looking, move |tell| {
            let offered = DatabaseFile::offered_blocking(&card, &aboard);
            tell(Told::Found(DatabaseSlot::Card(offered)));
        });
    }

    fn install(&mut self, file: &str) -> Option<DatabaseCommand> {
        let place = DatabaseFile::called(file).zip(self.own.clone());
        let Some((database, own)) = place else {
            return Some(DatabaseCommand::Ended(UpdateOutcome::StorageFault));
        };
        let card = self.card.clone();
        self.begin(Work::Installing, move |tell| {
            let copied = |percent| tell(Told::Copied(percent));
            tell(Told::Ended(copying::install_blocking(
                database, &card, &own, copied,
            )));
        })
    }

    /// Has a thread do `work`. What it returns is to be told when there is no thread for it.
    fn begin(
        &mut self,
        work: Work,
        does: impl FnOnce(&dyn Fn(Told)) + Send + 'static,
    ) -> Option<DatabaseCommand> {
        let (tell, told) = channel();
        let thread = std::thread::Builder::new()
            .name("databases on the card".to_owned())
            .spawn(move || {
                does(&|told| {
                    // The unit may be gone by the time there is something to tell.
                    tell.send(told).ok();
                });
            });
        match thread {
            Ok(_) => {
                self.work = Some((work, told));
                None
            }
            Err(error) => {
                warn!(%error, "no thread for the databases on the card");
                self.listing = None;
                let asked = work == Work::Installing;
                asked.then_some(DatabaseCommand::Ended(UpdateOutcome::StorageFault))
            }
        }
    }

    /// Lets the next step look through the card at once.
    #[cfg(test)]
    pub(super) const fn looked_again(&mut self) {
        self.looked = None;
    }

    /// Waits until the thread at work has something to tell, and takes it.
    #[cfg(test)]
    fn wait_blocking(&mut self, patience: Duration) -> Option<DatabaseCommand> {
        let (_, told) = self.work.as_ref()?;
        let told = told.recv_timeout(patience).ok()?;
        self.take(told)
    }
}

/// The files in the root of `card`; none when there is no such folder.
fn listed_blocking(card: &Path) -> Option<Listing> {
    let entries = std::fs::read_dir(card).ok()?;
    let files = entries.filter_map(|entry| {
        let entry = entry.ok()?;
        let name = entry.file_name().into_string().ok()?;
        let file = std::fs::metadata(entry.path()).ok()?;
        file.is_file()
            .then(|| (name, file.len(), file.modified().ok()))
    });
    let mut files: Listing = files.collect();
    files.sort_unstable();
    Some(files)
}
