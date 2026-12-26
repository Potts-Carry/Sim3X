//! Goes through every page, window, tab and list of the display by itself, presses what can be
//! pressed and turns what can be turned, and writes down what came of it.
//!
//! It is one more display of the simulator: it joins the panel's link, works a
//! [`DisplayUnit`](sim3x::DisplayUnit) of its own and needs no window and no mouse. What the
//! display then asks of the avionics goes through a gate, [`gate::passage`]: only what can be
//! put back at once reaches a simulator, and it is put back. All else is written down as held
//! back. With no simulator it walks through the demonstration, where everything is done.

mod aboard;
mod arguments;
mod camera;
mod compare;
mod demonstration;
mod error;
mod gate;
mod host;
mod report;
#[cfg(test)]
mod tests;
mod walker;

use tracing::{info, warn};

use aboard::Aboard;
use camera::Camera;
use demonstration::Demonstration;
use host::Host;
use walker::Walker;

pub use arguments::{WalkArguments, walk_command};
pub use error::WalkError;

/// Walks, compares two walks or puts settings back, as `arguments` say.
///
/// # Errors
///
/// When the simulator does not answer, may not be disturbed or did not take its settings back,
/// or a file cannot be read or written.
pub fn walk_blocking(arguments: &WalkArguments) -> Result<(), WalkError> {
    match arguments {
        WalkArguments::Compare(tables) => {
            let differences = compare::files_blocking(tables)?;
            for line in &differences {
                info!("{line}");
            }
            info!("{} differences", differences.len());
            Ok(())
        }
        WalkArguments::PutBack { host, settings } => host::put_back_blocking(host, settings),
        WalkArguments::Walk {
            out,
            host: None,
            pictures,
            most,
        } => {
            folder_blocking(out)?;
            go_blocking(&mut Demonstration::new(), out, *pictures, *most)
        }
        WalkArguments::Walk {
            out,
            host: Some(host),
            pictures,
            most,
        } => {
            folder_blocking(out)?;
            go_blocking(&mut Host::join_blocking(host, out)?, out, *pictures, *most)
        }
    }
}

fn folder_blocking(folder: &std::path::Path) -> Result<(), WalkError> {
    std::fs::create_dir_all(folder).map_err(WalkError::file(folder))
}

fn go_blocking(
    aboard: &mut impl Aboard,
    out: &std::path::Path,
    pictures: bool,
    most: usize,
) -> Result<(), WalkError> {
    let camera = pictures.then(|| Camera::new_blocking(out)).transpose()?;
    let mut walker = Walker::new(aboard, most, camera)?;
    let ended = walker.walk_blocking();
    let left = walker.aboard.put_back_blocking();
    // What was found is worth keeping even if the walk had to end.
    let found = walker.found;
    report::write_blocking(&found, out)?;
    for (verdict, count) in report::sums(&found) {
        info!("{verdict}: {count}");
    }
    if found.cut_short {
        warn!("the walk was cut short after {most} presses: not everything was tried");
    }
    left.and(ended)
}
