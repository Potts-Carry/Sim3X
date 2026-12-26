//! Which display of this computer has the floor.
//!
//! The panel in a cockpit and the one in a window may be told to be heard both, and show the
//! same avionics. The one in the cockpit then speaks. It holds the lock of a file for as long,
//! which the system takes from a program that ends, however it ends.

#[cfg(test)]
mod tests;

use std::fs::{File, TryLockError};
use std::path::Path;

use tracing::warn;

/// The file that is locked, in the folder of the window's display.
const FILE: &str = "speaks.lock";

/// Where the panel is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Stand {
    /// In a window, or on a tablet.
    Window,
    /// On a screen in a simulator's cockpit.
    Cockpit,
}

/// The right to speak, as one display has it.
#[derive(Debug)]
pub(super) struct Floor {
    stand: Stand,
    file: Option<File>,
    held: bool,
}

impl Floor {
    /// For the display at `stand`, by the file in `folder`, the same for all of this user.
    pub(super) fn new(stand: Stand, folder: &Path) -> Self {
        let mut options = File::options();
        options.create(true).truncate(false).read(true).write(true);
        let file = options.open(folder.join(FILE));
        let file = file.inspect_err(|error| warn!(%error, "two displays may be heard at once"));
        Self {
            stand,
            file: file.ok(),
            held: false,
        }
    }

    /// Whether this display may be heard now, if it `wants` to. To be asked for every frame.
    pub(super) fn is_ours(&mut self, wants: bool) -> bool {
        let Some(file) = &self.file else {
            return wants;
        };
        match self.stand {
            Stand::Cockpit => {
                if wants && !self.held {
                    // A window may be looking just now. Then it is held from the next frame on.
                    self.held = file.try_lock().is_ok();
                } else if !wants && self.held {
                    self.held = file.unlock().is_err();
                }
                wants
            }
            Stand::Window => {
                let taken = matches!(file.try_lock_shared(), Err(TryLockError::WouldBlock));
                if !taken {
                    file.unlock().ok();
                }
                wants && !taken
            }
        }
    }
}
