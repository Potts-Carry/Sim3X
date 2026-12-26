//! The files of the package, and the two that tell the simulator of them.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde_json::json;

/// The folder of the package.
pub const NAME: &str = "sim3x-cockpit";

/// Every file, and its path in the package.
const FILES: [(&str, &str); 3] = [
    (
        "html_ui/Plugins/sim3x-cockpit.xml",
        include_str!("../package/html_ui/Plugins/sim3x-cockpit.xml"),
    ),
    (
        "html_ui/Sim3X/cockpit.js",
        include_str!("../package/html_ui/Sim3X/cockpit.js"),
    ),
    (
        "html_ui/Sim3X/keys.js",
        include_str!("../package/html_ui/Sim3X/keys.js"),
    ),
];

/// The time that every file has, in the simulator's count: 100 nanoseconds since 1601. It is
/// that of 1 January 2026, so that the same package has the same bytes.
const WRITTEN: u64 = 134_116_992_000_000_000;

/// Why the package could not be written.
#[derive(Debug, thiserror::Error)]
pub enum PackageError {
    /// The folder to write into is not there.
    #[error("there is no folder {0}")]
    NoFolder(PathBuf),
    /// A file could not be written.
    #[error("cannot write {path}: {source}")]
    Write {
        /// The file or folder.
        path: PathBuf,
        /// Why.
        source: io::Error,
    },
}

/// Writes the package into `folder`, over an older one, and gives the package's own folder.
///
/// # Errors
///
/// When `folder` is not there or cannot be written into.
pub fn write_into(folder: &Path) -> Result<PathBuf, PackageError> {
    if !folder.is_dir() {
        return Err(PackageError::NoFolder(folder.to_owned()));
    }
    let package = folder.join(NAME);
    for (path, text) in FILES {
        write(&package.join(path), text)?;
    }
    write(&package.join("manifest.json"), &manifest())?;
    // The last, since the simulator goes by it.
    write(&package.join("layout.json"), &layout())?;
    Ok(package)
}

fn write(path: &Path, text: &str) -> Result<(), PackageError> {
    let folder = path.parent().map_or(Ok(()), fs::create_dir_all);
    folder
        .and_then(|()| fs::write(path, text))
        .map_err(|source| PackageError::Write {
            path: path.to_owned(),
            source,
        })
}

fn layout() -> String {
    let content: Vec<_> = FILES
        .iter()
        .map(|(path, text)| json!({ "path": path, "size": text.len(), "date": WRITTEN }))
        .collect();
    format!("{:#}\n", json!({ "content": content }))
}

fn manifest() -> String {
    let manifest = json!({
        "dependencies": [],
        "content_type": "MISC",
        "title": "Sim3X in the cockpit",
        "manufacturer": "",
        "creator": "Sim3X",
        "package_version": env!("CARGO_PKG_VERSION"),
        "minimum_game_version": "1.0.0",
        "release_notes": { "neutral": { "LastUpdate": "", "OlderHistory": "" } },
    });
    format!("{manifest:#}\n")
}

#[cfg(test)]
mod tests;
