//! The files of flight plans and waypoints on the card.

use std::fs::{File, OpenOptions};
use std::io::{ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use sim3x_avionics::command::Command;
use sim3x_avionics::suite::fms::{Card as Inserted, CardCommand, CardJob, PlanCommand};
use web_time::Instant;

use super::{StorageError, at, regret};

/// How often the folder is looked through, for a person may put files in it.
const LOOKED_THROUGH: Duration = Duration::from_secs(2);
/// The most files that are shown to the crew.
const MOST: usize = 200;
/// A plan or a list of waypoints is far shorter, bytes.
const LONGEST: u64 = 4 << 20;

/// The card in the slot.
#[derive(Debug)]
pub(super) struct Card {
    folder: PathBuf,
    looked: Option<Instant>,
    names: Option<Vec<String>>,
}

impl Card {
    pub(super) const fn new(folder: PathBuf) -> Self {
        Self {
            folder,
            looked: None,
            names: None,
        }
    }

    /// Lets the next step look through the folder again.
    #[cfg(test)]
    pub(super) const fn looked_again(&mut self) {
        self.looked = None;
    }

    /// Does the job the avionics have for it, or tells them what is on it when that is not
    /// what they know. `text` is what a file is to hold.
    pub(super) fn step_blocking(
        &mut self,
        known: &Inserted,
        text: impl FnOnce() -> Option<String>,
    ) -> Option<Command> {
        let told = match &known.job {
            Some(CardJob::Read(name)) => match self.read_blocking(name) {
                Ok(text) => CardCommand::Text(text),
                Err(error) => {
                    regret(&error, "a file on the card is not read");
                    CardCommand::Failed
                }
            },
            Some(CardJob::Write { name, .. }) => match self.write_blocking(name, text()) {
                Ok(()) => {
                    self.looked = None;
                    CardCommand::Written
                }
                Err(error) => {
                    regret(&error, "a file is not written to the card");
                    CardCommand::Failed
                }
            },
            None => {
                self.look_blocking();
                if self.names == known.files {
                    return None;
                }
                let inserted = self.names.clone().map(CardCommand::Inserted);
                inserted.unwrap_or(CardCommand::Removed)
            }
        };
        Some(Command::Plan(PlanCommand::Card(told)))
    }

    fn look_blocking(&mut self) {
        let since = self.looked.map(|looked| looked.elapsed());
        if since.is_some_and(|since| since < LOOKED_THROUGH) {
            return;
        }
        self.looked = Some(Instant::now());
        self.names = std::fs::read_dir(&self.folder).ok().map(|entries| {
            let names = entries.filter_map(|entry| {
                let entry = entry.ok()?;
                let name = entry.file_name().into_string().ok()?;
                let lower = name.to_lowercase();
                let ours = lower.ends_with(".fpl") || lower.ends_with(".gpx");
                (ours && !name.starts_with('.') && entry.file_type().ok()?.is_file())
                    .then_some(name)
            });
            let mut names: Vec<String> = names.collect();
            names.sort_unstable();
            names.truncate(MOST);
            names
        });
    }

    /// Where the file of a `name` is, which must be a name and no way to another folder.
    fn path(&self, name: &str) -> Result<PathBuf, StorageError> {
        let path = self.folder.join(name);
        let plain = Path::new(name).file_name().is_some_and(|own| own == name);
        if plain {
            Ok(path)
        } else {
            Err(at(&path)(ErrorKind::InvalidFilename.into()))
        }
    }

    fn read_blocking(&self, name: &str) -> Result<String, StorageError> {
        let path = self.path(name)?;
        let file = File::open(&path).map_err(at(&path))?;
        let mut bytes = Vec::new();
        file.take(LONGEST + 1)
            .read_to_end(&mut bytes)
            .map_err(at(&path))?;
        if bytes.len() as u64 > LONGEST {
            return Err(at(&path)(ErrorKind::FileTooLarge.into()));
        }
        // What is no text is told apart by whoever reads the file.
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }

    /// Writes a new file. One that is there with the same text was written before the
    /// flight was taken back, and is left as it is; any other is someone's.
    fn write_blocking(&self, name: &str, text: Option<String>) -> Result<(), StorageError> {
        let path = self.path(name)?;
        let text = text.ok_or_else(|| at(&path)(ErrorKind::InvalidInput.into()))?;
        let mut file = match OpenOptions::new().write(true).create_new(true).open(&path) {
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {
                let same = self.read_blocking(name)? == text;
                return same.then_some(()).ok_or_else(|| at(&path)(error));
            }
            opened => opened.map_err(at(&path))?,
        };
        file.write_all(text.as_bytes()).map_err(at(&path))
    }
}
