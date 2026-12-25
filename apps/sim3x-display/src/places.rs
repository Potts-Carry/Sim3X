//! Where the display keeps what is its own on this computer.

#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};

/// The folders of the display.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Places {
    /// What it remembers until the next time.
    pub(crate) memory: PathBuf,
    /// Map tiles it can load again.
    pub(crate) tiles: PathBuf,
}

impl Places {
    /// Those of this user, or ones for the time being when the user has no place.
    pub(crate) fn of_user() -> Self {
        if cfg!(windows) {
            let data = std::env::var_os("LOCALAPPDATA").filter(|data| !data.is_empty());
            Self::on_windows(&data.map_or_else(std::env::temp_dir, PathBuf::from))
        } else {
            let home = std::env::var_os("HOME");
            Self::at_home(&home.map_or_else(std::env::temp_dir, PathBuf::from))
        }
    }

    /// Those in the folder `home` of a user.
    fn at_home(home: &Path) -> Self {
        let library = home.join("Library");
        Self {
            memory: library.join("Application Support/Sim3X Display"),
            tiles: library.join("Caches/Sim3X Display/tiles"),
        }
    }

    /// Those in the folder `data`, where programs keep what stays on one computer.
    fn on_windows(data: &Path) -> Self {
        let own = data.join("Sim3X Display");
        Self {
            tiles: own.join("tiles"),
            memory: own,
        }
    }
}
