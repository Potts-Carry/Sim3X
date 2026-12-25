//! The file of checklists in the root of the card.

#[cfg(test)]
mod tests;

use std::fs::File;
use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use sim3x_avionics::checklists::LONGEST;
use sim3x_avionics::command::{CheckCommand, Command};
use sim3x_avionics::suite::checks::Checks;
use web_time::Instant;

use super::{StorageError, at, regret};

const NAME: &str = "checklists.txt";
/// How often it is looked for, for a person may put one there or change it.
const LOOKED_FOR: Duration = Duration::from_secs(2);

/// The file, and what was in it.
#[derive(Debug)]
pub(super) struct ChecklistFile {
    path: PathBuf,
    looked: Option<Instant>,
    /// The size and the time of the file that was read last.
    known: Option<(u64, Option<SystemTime>)>,
    text: Option<String>,
}

impl ChecklistFile {
    pub(super) fn on(card: &Path) -> Self {
        Self {
            path: card.join(NAME),
            looked: None,
            known: None,
            text: None,
        }
    }

    /// Lets the next step look for the file again.
    #[cfg(test)]
    pub(super) const fn looked_again(&mut self) {
        self.looked = None;
    }

    /// Tells the avionics what is in the file when that is not what they know.
    pub(super) fn step_blocking(&mut self, known: &Checks) -> Option<Command> {
        let since = self.looked.map(|looked| looked.elapsed());
        if since.is_none_or(|since| since >= LOOKED_FOR) {
            self.looked = Some(Instant::now());
            self.look_blocking();
        }
        let text = self.text.as_deref();
        (!known.knows(text)).then(|| Command::Check(CheckCommand::Card(self.text.clone())))
    }

    fn look_blocking(&mut self) {
        let file = std::fs::metadata(&self.path).ok();
        let file = file.filter(std::fs::Metadata::is_file);
        let found = file.map(|file| (file.len(), file.modified().ok()));
        if found == self.known {
            return;
        }
        self.known = found;
        self.text = match read_blocking(&self.path) {
            Ok(text) => Some(text),
            Err(StorageError::Disk { source, .. }) if source.kind() == ErrorKind::NotFound => None,
            Err(error) => {
                regret(&error, "the checklists on the card are not read");
                // It is tried again, for the card may just be going in.
                self.known = None;
                None
            }
        };
    }
}

fn read_blocking(path: &Path) -> Result<String, StorageError> {
    let file = File::open(path).map_err(at(path))?;
    let mut bytes = Vec::new();
    // One byte more than there may be tells whoever reads the text that it is too long.
    file.take(LONGEST as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(at(path))?;
    // Nor is what is no text told from the rest here.
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}
