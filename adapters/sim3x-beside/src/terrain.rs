//! The height of the ground, which the simulators do not tell, and the database it is part of.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use sim_glass_heights::{Fetch, Heights, Https};
use sim3x_avionics::earth::LatLon;
use sim3x_navdata::{Parts, Sim3xNavDb};
use tracing::{info, warn};

use crate::setup::Terrain;

/// The folder for the tiles in that of the unit, unless another is named.
const FOLDER: &str = "terrain";

/// The heights for a unit whose own things are in `folder`, as the `setup` wants them. Without
/// them the avionics work, and say that nothing watches the ground.
pub(crate) fn heights(folder: &Path, setup: Terrain) -> Option<Arc<Heights>> {
    let folder = setup.folder.unwrap_or_else(|| folder.join(FOLDER));
    let fetch = (!setup.offline).then(network).flatten();
    let is_fetched = fetch.is_some();
    let shown = folder.display().to_string();
    let heights = Heights::open(folder, fetch)
        .inspect_err(|error| warn!(%error, "the heights of the ground are not known"))
        .ok()?;
    info!(folder = shown, is_fetched, "{}", heights.credit());
    Some(Arc::new(heights))
}

fn network() -> Option<Box<dyn Fetch>> {
    match Https::new() {
        Ok(network) => Some(Box::new(network)),
        Err(error) => {
            let error = &error as &dyn std::error::Error;
            warn!(error, "terrain heights are not fetched");
            None
        }
    }
}

/// The database from what is in `directories`, by the airports in force at `utc_s` or, where the
/// time of the flight is not known, by the clock of this computer, and with the `heights`.
pub(crate) fn database(
    directories: &[PathBuf],
    utc_s: Option<i64>,
    heights: Option<&Arc<Heights>>,
) -> Sim3xNavDb {
    let parts = utc_s.map_or_else(
        || Parts::find(directories),
        |utc_s| Parts::find_on(directories, utc_s),
    );
    let parts = match heights.map(Arc::clone) {
        // Above mean sea level, as the avionics want them.
        Some(heights) => parts.with_terrain(move |at: LatLon| heights.height_msl_ft(at)),
        None => parts,
    };
    Sim3xNavDb::from_parts_that_read(parts)
}
