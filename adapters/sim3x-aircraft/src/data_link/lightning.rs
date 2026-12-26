//! Lightning strikes, where the storms of the simulated air flash.

use sim_geo::Geodetic;
use sim3x_avionics::earth::{FEET_PER_METRE, LatLon};
use sim3x_stations::chance;

use super::Air;

/// Cells in a row, and rows.
const COLUMNS: usize = 48;
/// Width and height of a cell, degrees: about as wide as the storm whose flashes the air
/// counts.
const CELL_DEG: f64 = 0.1;
/// Cells in a piece.
const PIECE: usize = 48;
/// The height at which the air is asked, feet.
const HEIGHT_FT: f64 = 10_000.0;
/// Strikes of the last minutes are sent.
const LAST_MIN: f64 = 7.0;
/// The part of the flashes that strikes the ground.
const TO_THE_GROUND: f64 = 0.25;
/// Strikes sent for one cell at the most.
const MOST: u32 = 20;

/// The strikes, partly received.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Strikes {
    pub(super) of: Vec<LatLon>,
    /// Rows from the equator and columns from the first meridian to the south-west corner.
    corner: [i64; 2],
    cells: usize,
}

impl Strikes {
    /// Those around `at`.
    pub(super) fn around(at: LatLon) -> Self {
        let half = (COLUMNS / 2) as i64;
        Self {
            of: Vec::new(),
            corner: [at.lat_deg, at.lon_deg].map(|deg| (deg / CELL_DEG).floor() as i64 - half),
            cells: 0,
        }
    }

    /// Receives one piece, and says whether it was the last.
    pub(super) fn receive(&mut self, air: Air<'_>) -> bool {
        let end = (self.cells + PIECE).min(COLUMNS * COLUMNS);
        let [south, west] = self.corner;
        for index in self.cells..end {
            let row = south + (index / COLUMNS) as i64;
            let column = west + (index % COLUMNS) as i64;
            self.of.extend(strikes([row, column], air));
        }
        self.cells = end;
        end == COLUMNS * COLUMNS
    }
}

/// The strikes in one cell in the last minutes. Where they were, only chance can tell.
fn strikes([row, column]: [i64; 2], air: Air<'_>) -> impl Iterator<Item = LatLon> {
    let place = |row: f64, column: f64| LatLon::new(row * CELL_DEG, column * CELL_DEG);
    let middle = place(row as f64 + 0.5, column as f64 + 0.5);
    let at = Geodetic::from_degrees(middle.lat_deg, middle.lon_deg, HEIGHT_FT / FEET_PER_METRE);
    let sample = air.field.sample(&at, air.utc);
    let flashes = sample.map_or(0.0, |s| s.weather.lightning_flash_rate_per_min.max(0.0));
    let minute = (air.utc.unix_seconds() / 60.0).floor() as i64;
    let spread = move |of: i64| chance(&[row, column, minute, of]);
    let expected = flashes * LAST_MIN * TO_THE_GROUND;
    // What is left of a strike is one now and then.
    let count = ((expected + spread(0)) as u32).min(MOST);
    (1..=i64::from(count)).map(move |strike| {
        place(
            row as f64 + spread(2 * strike),
            column as f64 + spread(2 * strike + 1),
        )
    })
}
