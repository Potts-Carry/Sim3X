//! Where a host finds the unit's navigation data on its computer, and keeps what is the
//! unit's own.

use std::path::{Path, PathBuf};

/// The directories with navigation data and charts this computer has, the most trusted
/// first: the user's own, the one this workspace prepares for the tablet, and the newest
/// cycle built beside it.
#[must_use]
pub fn navigation_data() -> Vec<PathBuf> {
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut directories: Vec<PathBuf> = unit_folder("navdata").into_iter().collect();
    directories.push(workspace.join("target/ipad-bundle-resources"));
    let home = std::env::var_os("HOME").map(PathBuf::from);
    directories.extend(home.and_then(|home| newest_cycle(&home)));
    directories.retain(|directory| directory.is_dir());
    directories
}

fn newest_cycle(home: &Path) -> Option<PathBuf> {
    let cycles = std::fs::read_dir(home.join("Flightbag/dist/cycles")).ok()?;
    let cycles = cycles.filter_map(|cycle| Some(cycle.ok()?.path()));
    cycles.filter(|cycle| cycle.is_dir()).max()
}

/// The folder `name` among what programs keep for this user, such as that for the memory
/// and the card of a unit. None when the user has no such place.
#[must_use]
pub fn unit_folder(name: &str) -> Option<PathBuf> {
    let variable = |name| std::env::var_os(name).filter(|value| !value.is_empty());
    let data = if cfg!(target_os = "macos") {
        PathBuf::from(variable("HOME")?).join("Library/Application Support")
    } else if cfg!(target_os = "windows") {
        PathBuf::from(variable("LOCALAPPDATA")?)
    } else {
        variable("XDG_DATA_HOME").map(PathBuf::from).or_else(|| {
            let home = PathBuf::from(variable("HOME")?);
            Some(home.join(".local/share"))
        })?
    };
    Some(data.join("Simulate").join(name))
}
