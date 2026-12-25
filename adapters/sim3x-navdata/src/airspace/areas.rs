//! The airspace the archive does not have: radar service areas, veils, identification zones
//! and special air traffic rules.
//!
//! `scripts/fetch-airspace-areas.py` gathers it from the FAA's map layers, and says how the
//! file is laid out.

use serde::Deserialize;
use sim3x_avionics::earth::LatLon;
use sim3x_avionics::navdata::AirspaceClass;

use super::{Limit, NO_CEILING_FT, Volume};
use crate::error::NavDataError;
use crate::grid::Bounds;

#[derive(Deserialize)]
struct File {
    /// The day the FAA changed any of it last, `2026/12/23`.
    effective: String,
    areas: Vec<Area>,
}

/// Name, type, floor, ceiling and outline.
#[derive(Deserialize)]
struct Area(String, Kind, Published, Option<Published>, Vec<(f64, f64)>);

#[derive(Clone, Copy, Deserialize)]
enum Kind {
    #[serde(rename = "TRSA")]
    RadarService,
    #[serde(rename = "MODE-C")]
    Veil,
    #[serde(rename = "ADIZ")]
    Identification,
    #[serde(rename = "SATA")]
    SpecialRules,
}

/// Feet, and what they are above.
#[derive(Clone, Copy, Deserialize)]
struct Published(f64, Datum);

#[derive(Clone, Copy, Deserialize)]
enum Datum {
    #[serde(rename = "MSL")]
    Sea,
    #[serde(rename = "SFC")]
    Surface,
}

impl From<Published> for Limit {
    fn from(Published(feet, datum): Published) -> Self {
        match datum {
            Datum::Sea => Self::Msl(feet),
            Datum::Surface => Self::Agl(feet),
        }
    }
}

impl Area {
    fn volume(self) -> Option<Volume> {
        let Self(name, kind, floor, ceiling, outline) = self;
        let mut outline: Vec<LatLon> = outline
            .into_iter()
            .map(|(lat, lon)| LatLon::new(lat, lon))
            .collect();
        // An outline here closes by itself: its last corner is not its first again.
        if outline.len() > 1 && outline.first() == outline.last() {
            outline.pop();
        }
        Some(Volume {
            name,
            class: match kind {
                Kind::RadarService => AirspaceClass::RadarService,
                Kind::Veil => AirspaceClass::ModeCVeil,
                Kind::Identification => AirspaceClass::Identification,
                Kind::SpecialRules => AirspaceClass::Other,
            },
            floor: floor.into(),
            ceiling: ceiling.map_or(Limit::Msl(NO_CEILING_FT), Limit::from),
            bounds: Bounds::of(&outline)?,
            agency: None,
            published: String::new(),
            outline,
        })
    }
}

/// The volumes of a file, and the day it is of.
pub(super) fn read(json: &[u8]) -> Result<(Vec<Volume>, String), NavDataError> {
    let file: File = serde_json::from_slice(json).map_err(|error| NavDataError::Airspace {
        detail: format!("the areas beside the archive: {error}"),
    })?;
    let volumes = file.areas.into_iter().filter_map(Area::volume);
    Ok((volumes.collect(), file.effective))
}
