//! The terrain near the aircraft's altitude.

use sim_glass::{MapProjection, Rgba8, Theme};

use sim3x_avionics::Suite;

use super::super::super::cache::{RELIEF_SIDE, Relief};
use super::cells::{Cells, Shading, cells};
use super::sky::NOT_COVERED;

/// Yellow of what stands within the caution elevation.
const NEAR: Rgba8 = Rgba8::rgb(232, 204, 0);
/// What stands this little under the aircraft is as high as it, feet.
const LEVEL_FT: f64 = 100.0;
/// On the ground only what stands this far above the aircraft is coloured, so that the
/// airport's own hills are not, feet.
const GROUND_FT: f64 = 400.0;

/// From which heights above the sea on terrain and obstacles are coloured, feet.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Bands {
    /// Red from here on.
    pub(crate) red_ft: f64,
    /// Yellow from here on, but on the ground.
    pub(crate) yellow_ft: Option<f64>,
}

impl Bands {
    /// The bands the aircraft is in. There are none while its altitude is not known or the
    /// terrain aboard cannot be read right.
    pub(crate) fn of(suite: &Suite) -> Option<Self> {
        if suite.sensed.terrain_failed {
            return None;
        }
        let altitude = suite.sensed.gps?.altitude_ft;
        let caution = suite.settings.hazards.terrain.caution.ft();
        Some(if suite.sensed.on_ground {
            Self {
                red_ft: altitude + GROUND_FT,
                yellow_ft: None,
            }
        } else {
            Self {
                red_ft: altitude - LEVEL_FT,
                yellow_ft: Some(altitude - caution),
            }
        })
    }

    /// The colour of what reaches up to `height_ft`.
    pub(crate) fn colour(&self, height_ft: f64) -> Option<Rgba8> {
        if height_ft > self.red_ft {
            Some(Theme::RED)
        } else if self.yellow_ft.is_some_and(|yellow| height_ft > yellow) {
            Some(NEAR)
        } else {
            None
        }
    }

    /// The bands from the lowest on: the height each begins at and its colour.
    pub(crate) fn listed(&self) -> Vec<(f64, Rgba8)> {
        let yellow = self.yellow_ft.map(|from| (from, NEAR));
        yellow
            .into_iter()
            .chain([(self.red_ft, Theme::RED)])
            .collect()
    }

    /// The colours from the lowest on, and how far above the aircraft each begins, feet.
    /// They are known without its altitude.
    pub(crate) fn steps(suite: &Suite) -> Vec<(Rgba8, f64)> {
        if suite.sensed.on_ground {
            return vec![(Theme::RED, GROUND_FT)];
        }
        let caution = suite.settings.hazards.terrain.caution.ft();
        vec![(NEAR, -caution), (Theme::RED, -LEVEL_FT)]
    }
}

/// The terrain near the aircraft's altitude, and where its height is not known: without a
/// colour that would pass for ground far below.
pub(crate) fn relief(suite: &Suite, map: &MapProjection, relief: &Relief) -> Shading {
    let Some(bands) = Bands::of(suite) else {
        return Shading::new();
    };
    let grid = Cells {
        corner: relief.corner,
        cell_deg: relief.cell_deg,
        columns: RELIEF_SIDE,
        count: relief.heights_ft.len(),
    };
    cells(map, &grid, |index| match relief.heights_ft.get(index)? {
        Some(height) => bands.colour(f64::from(*height)),
        None => Some(NOT_COVERED),
    })
}
