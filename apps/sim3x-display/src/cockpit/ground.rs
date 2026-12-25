//! The maps that may go into a cockpit.
//!
//! The picture for a cockpit is read back from the graphics processor. The terms of some maps
//! allow them on the screen alone, so only sources that are known to allow more are drawn here.
//! With any other the panel has no map, and crosses it out.

use sim_glass_maps::{Charts, MapSources};
use sim_maplibre::{
    AWS_TERRARIUM_DEM_URL_TEMPLATE, OPENFREEMAP_PLANET_TILEJSON_URL, SceneryEndpoints,
};
use tracing::warn;

/// Where the letters of the names on the vector tiles come from.
const LETTERS: &str = "https://tiles.openfreemap.org/fonts/";

/// The sources of the maps in the window, with `charts` among them, if their picture may be
/// read back.
pub(super) fn sources(charts: Charts) -> Option<MapSources> {
    let mut sources = MapSources::real_world().with_charts(charts);
    // The panel draws no photographs of the ground, and those named here may not be read back.
    sources.endpoints.ortho_tiles.clear();
    readable(sources)
}

/// `sources` if every one of them is known to allow that its picture is read back.
///
/// Each field is named, so that a source added to them does not compile until it is judged.
fn readable(sources: MapSources) -> Option<MapSources> {
    let MapSources {
        endpoints:
            SceneryEndpoints {
                dem_tiles,
                dem_maxzoom: _,
                ortho_tiles,
                ortho_maxzoom: _,
                vector_tilejson,
                nasr_airspace,
            },
        glyphs,
        // Archives on this computer, under the names of the charts the FAA publishes.
        charts: _,
    } = &sources;
    let vectors = vector_tilejson.as_deref();
    let known = dem_tiles == AWS_TERRARIUM_DEM_URL_TEMPLATE
        && ortho_tiles.is_empty()
        && vectors.is_none_or(|url| url == OPENFREEMAP_PLANET_TILEJSON_URL)
        && nasr_airspace.is_none()
        && glyphs.as_deref().is_none_or(|url| url.starts_with(LETTERS));
    if !known {
        warn!("a source of the maps may be for the screen alone: the cockpit gets no map");
    }
    known.then_some(sources)
}

#[cfg(test)]
mod tests {
    use super::*;

    const RESTRICTED: &str = "https://tile.googleapis.com/v1/3dtiles/root.json";

    #[test]
    fn the_maps_of_the_window_may_be_read_back_without_photographs() {
        let sources = sources(Charts::default()).unwrap();
        assert_eq!(sources.endpoints.ortho_tiles, "");
        assert_eq!(sources.glyphs, MapSources::real_world().glyphs);
    }

    #[test]
    fn a_source_for_the_screen_alone_leaves_the_map_out() {
        let spoil: [fn(&mut MapSources); 5] = [
            |sources| sources.endpoints.dem_tiles = RESTRICTED.to_owned(),
            |sources| sources.endpoints.ortho_tiles = RESTRICTED.to_owned(),
            |sources| sources.endpoints.vector_tilejson = Some(RESTRICTED.to_owned()),
            |sources| sources.endpoints.nasr_airspace = Some(RESTRICTED.into()),
            |sources| sources.glyphs = Some(RESTRICTED.to_owned()),
        ];
        for (index, spoil) in spoil.into_iter().enumerate() {
            let mut sources = sources(Charts::default()).unwrap();
            spoil(&mut sources);
            assert_eq!(readable(sources), None, "source {index}");
        }
        // As the engine names them, with photographs from the air.
        assert_eq!(readable(MapSources::real_world()), None);
    }
}
