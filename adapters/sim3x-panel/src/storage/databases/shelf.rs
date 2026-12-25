//! The folders of the databases that were installed: `000001`, `000002` and so on, and the one
//! a database is in until it is known to be whole.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use sim3x_navdata::DatabaseFile;

use super::{StorageError, at, regret};

const UNPROVEN: &str = "unproven";

/// The folders in `own` with the newest database of each kind, the last installed first. One
/// for which the host has something newer in its `directories` is left out. Removes those that
/// were replaced, and what was left of a copy when the power went.
pub(super) fn installed_blocking(
    own: &Path,
    directories: &[PathBuf],
) -> Result<Vec<PathBuf>, StorageError> {
    // This tells, too, whether anything can be written here.
    clear_blocking(&unproven_blocking(own)?)?;
    let (mut folders, mut known) = (Vec::new(), Vec::new());
    for (_, folder) in numbered_blocking(own)?.into_iter().rev() {
        let mut databases = DatabaseFile::offered_blocking(&folder, directories).into_iter();
        match databases.next() {
            Some(database) if !known.contains(&database.file) => {
                if database.on_card.is_some() && !database.is_outdated() {
                    folders.push(folder);
                }
                known.push(database.file);
            }
            _ => {
                if let Err(error) = clear_blocking(&folder) {
                    regret(&error, "a database that was replaced is not removed");
                }
            }
        }
    }
    Ok(folders)
}

/// An empty folder in `own` for a database that is not known to be whole.
pub(super) fn unproven_blocking(own: &Path) -> Result<PathBuf, StorageError> {
    let folder = own.join(UNPROVEN);
    clear_blocking(&folder)?;
    std::fs::create_dir_all(&folder).map_err(at(&folder))?;
    Ok(folder)
}

/// Puts what is in the folder `unproven` among those installed, and tells where.
pub(super) fn proven_blocking(own: &Path, unproven: &Path) -> Result<PathBuf, StorageError> {
    let last = numbered_blocking(own)?
        .pop()
        .map_or(0, |(number, _)| number);
    let folder = own.join(format!("{:06}", last.wrapping_add(1)));
    std::fs::rename(unproven, &folder).map_err(at(&folder))?;
    Ok(folder)
}

/// Removes `folder`, if there is one.
pub(super) fn clear_blocking(folder: &Path) -> Result<(), StorageError> {
    match std::fs::remove_dir_all(folder) {
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        removed => removed.map_err(at(folder)),
    }
}

/// The folders of installed databases by their numbers, the last one last.
fn numbered_blocking(own: &Path) -> Result<Vec<(u32, PathBuf)>, StorageError> {
    let entries = std::fs::read_dir(own).map_err(at(own))?;
    let numbered = entries.filter_map(|entry| {
        let entry = entry.ok()?;
        let number = entry.file_name().to_str()?.parse().ok()?;
        Some((number, entry.path()))
    });
    let mut folders: Vec<(u32, PathBuf)> = numbered.collect();
    folders.sort_unstable();
    Ok(folders)
}
