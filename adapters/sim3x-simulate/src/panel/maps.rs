//! The maps on the panel's screen.

use sim_glass_maps::{Charts, GlassMaps, MapSources};
use simulate_app::PanelFrame;
use tracing::warn;

use crate::aboard::Aboard;

/// Maps drawn by the engine of the simulator and from the same open tiles, but on surfaces
/// of their own: nothing laid over the outside view is on them.
pub(super) fn for_the_panel(frame: &PanelFrame<'_>, aboard: &Aboard) -> Option<GlassMaps> {
    let maps = frame.maps()?;
    let sources = maps
        .offline_dem_zoom
        .map_or_else(MapSources::real_world, MapSources::catalog)
        .with_charts(charts(aboard));
    GlassMaps::new(maps.runtime, sources)
        .inspect_err(|error| warn!(%error, "the panel has no maps"))
        .ok()
}

/// The published charts on this disk, which lie beside the navigation data.
#[cfg(not(target_arch = "wasm32"))]
fn charts(aboard: &Aboard) -> Charts {
    let (charts, left_out) = Charts::in_directories_blocking(&aboard.directories());
    for error in left_out {
        warn!(%error, "the panel lacks a chart");
    }
    charts
}

/// A page has no disk to have charts on.
#[cfg(target_arch = "wasm32")]
fn charts(_aboard: &Aboard) -> Charts {
    Charts::default()
}
