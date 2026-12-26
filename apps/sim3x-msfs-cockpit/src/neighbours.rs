//! The other packages in the simulator's folder, which are only read.
//!
//! Many packages add something to a display, and the simulator loads the scripts of all of them.
//! That goes well together. Two that each stand in the place of the whole display do not: so a
//! package that does says it in a file of its own, [`CLAIM`].

use std::fs;
use std::path::{Path, PathBuf};

/// The file in which a package names the displays in whose place it stands. Each has a line with
/// the virtual path of the folder its page is in, in small letters, with forward slashes and none at
/// the end. The simulator does not know of the file: it is not in `layout.json`.
pub(crate) const CLAIM: &str = "covers-displays.txt";

/// A display of the simulator.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Display {
    /// What a plugin calls it.
    pub(crate) name: &'static str,
    /// The virtual path of the folder with its page, as it stands in a [`CLAIM`].
    pub(crate) folder: &'static str,
}

/// The packages that have to do with one display, by their folders' names.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct Neighbours {
    /// Those that say they stand in its place.
    pub(crate) covering: Vec<String>,
    /// Those that name it, or bring a page for it, and say nothing of what they cover.
    pub(crate) naming: Vec<String>,
}

/// Finds the packages in `folder`, but for the one called `own`, that have to do with `display`.
/// What cannot be read there has nothing to do with it.
pub(crate) fn find(folder: &Path, own: &str, display: Display) -> Neighbours {
    let mut found = Neighbours::default();
    for package in entries(folder) {
        let Some(name) = package.file_name().map(|name| name.to_string_lossy()) else {
            continue;
        };
        // Windows does not tell capitals apart.
        if name.eq_ignore_ascii_case(own) {
            continue;
        }
        match fs::read_to_string(package.join(CLAIM)) {
            Ok(claim) if claims(&claim, display) => found.covering.push(name.into_owned()),
            Ok(_) => {}
            Err(_) if names(&package, display) => found.naming.push(name.into_owned()),
            Err(_) => {}
        }
    }
    found
}

/// What is in `folder`, by its name.
fn entries(folder: &Path) -> Vec<PathBuf> {
    let read = fs::read_dir(folder).into_iter().flatten().flatten();
    let mut entries: Vec<_> = read.map(|entry| entry.path()).collect();
    entries.sort();
    entries
}

/// Whether a line of `claim` is the folder of `display`, be it written less strictly than it is to
/// be.
fn claims(claim: &str, display: Display) -> bool {
    let written = |line: &str| line.trim().replace('\\', "/").to_lowercase();
    claim
        .lines()
        .any(|line| written(line).trim_end_matches('/') == display.folder)
}

fn names(package: &Path, display: Display) -> bool {
    let quoted = ['"', '\''].map(|quote| format!("{quote}{}{quote}", display.name));
    let plugins = entries(&package.join("html_ui/Plugins"));
    let mut texts = plugins
        .iter()
        .filter_map(|path| fs::read_to_string(path).ok());
    package.join(display.folder).exists()
        || texts.any(|text| quoted.iter().any(|name| text.contains(name)))
}

#[cfg(test)]
mod tests;
