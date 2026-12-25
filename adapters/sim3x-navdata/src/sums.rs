//! The sums that stand beside files, `airspace.pmtiles.sha256` beside `airspace.pmtiles`: a
//! line with the SHA-256 of the file in hexadecimal digits, and then its name.

#[cfg(test)]
mod tests;

use std::fmt::Write;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::error::NavDataError;

/// How much is read at a time, bytes.
const PIECE: usize = 1 << 20;

/// The file with the sum of `name` in `folder`, and its name, if there is one.
pub(crate) fn beside(folder: &Path, name: &str) -> Option<(PathBuf, String)> {
    let sum = format!("{name}.sha256");
    let path = folder.join(&sum);
    path.is_file().then_some((path, sum))
}

/// Refuses the file `name` in `folder` when a sum stands beside it that is not its own.
pub(crate) fn check_blocking(folder: &Path, name: &str) -> Result<(), NavDataError> {
    let Some((sum, _)) = beside(folder, name) else {
        return Ok(());
    };
    let path = folder.join(name);
    let told = std::fs::read_to_string(&sum).map_err(failed(&sum))?;
    let told = told.split_whitespace().next().unwrap_or_default();
    let found = of_blocking(&path)?;
    if told.eq_ignore_ascii_case(&found) {
        Ok(())
    } else {
        Err(NavDataError::Sum { path })
    }
}

fn of_blocking(path: &Path) -> Result<String, NavDataError> {
    let mut file = File::open(path).map_err(failed(path))?;
    let mut sum = Sha256::new();
    let mut piece = vec![0; PIECE];
    loop {
        let read = file.read(&mut piece).map_err(failed(path))?;
        if read == 0 {
            break;
        }
        sum.update(piece.get(..read).unwrap_or_default());
    }
    let digits = sum.finalize().iter().fold(String::new(), |mut text, byte| {
        // Writing to a text does not fail.
        write!(text, "{byte:02x}").ok();
        text
    });
    Ok(digits)
}

fn failed(path: &Path) -> impl Fn(std::io::Error) -> NavDataError + use<> {
    let path = path.to_owned();
    move |source| NavDataError::Read {
        path: path.clone(),
        source,
    }
}
