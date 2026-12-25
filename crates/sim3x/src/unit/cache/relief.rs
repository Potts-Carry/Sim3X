//! Terrain heights beneath the map, sampled on a grid.

use sim3x_avionics::earth::LatLon;
use sim3x_avionics::navdata::NavDb;

/// Rows and columns of the grid.
pub(crate) const SIDE: usize = 72;
/// How far past the range the grid reaches, so a turn of the map uncovers nothing empty.
const REACH: f64 = 1.6;
/// Seconds the grid holds at most.
const HOLD_S: f64 = 20.0;
/// The same while a height is not known: the host may be about to learn it.
const HOLED_S: f64 = 2.0;

/// Terrain heights on a grid of latitudes and longitudes.
#[derive(Debug, Clone, Default)]
pub(crate) struct Relief {
    centre: Option<(LatLon, f64)>,
    at_s: f64,
    /// The south-west corner.
    pub(crate) corner: LatLon,
    /// Height and width of a cell, degrees.
    pub(crate) cell_deg: [f64; 2],
    /// Heights above mean sea level, feet, by row from the south-west corner.
    pub(crate) heights_ft: Vec<Option<f32>>,
}

impl Relief {
    /// Samples the heights again when the map moved an eighth of its range or was
    /// zoomed.
    pub(super) fn refresh(&mut self, centre: LatLon, range_nm: f64, db: &dyn NavDb, now_s: f64) {
        let hold_s = if self.heights_ft.contains(&None) {
            HOLED_S
        } else {
            HOLD_S
        };
        let holds = self.centre.is_some_and(|(at, range)| {
            range.total_cmp(&range_nm).is_eq()
                && at.distance_nm(centre) < range_nm / 8.0
                && now_s - self.at_s < hold_s
        });
        if holds {
            return;
        }
        self.centre = Some((centre, range_nm));
        self.at_s = now_s;
        let half_lat = range_nm * REACH / 60.0;
        let half_lon = half_lat / centre.lat_deg.to_radians().cos().max(0.05);
        let side = SIDE as f64;
        self.corner = LatLon::new(centre.lat_deg - half_lat, centre.lon_deg - half_lon);
        self.cell_deg = [2.0 * half_lat / side, 2.0 * half_lon / side];
        let [tall, wide] = self.cell_deg;
        let corner = self.corner;
        self.heights_ft = (0..SIDE * SIDE)
            .map(|index| {
                let (row, column) = ((index / SIDE) as f64 + 0.5, (index % SIDE) as f64 + 0.5);
                let at = LatLon::new(corner.lat_deg + row * tall, corner.lon_deg + column * wide);
                db.terrain_ft(at).map(|ft| ft as f32)
            })
            .collect();
    }

    /// Height of the ground at `at`, feet above mean sea level, between those of the grid.
    pub(crate) fn ground_ft(&self, at: LatLon) -> Option<f64> {
        let [tall, wide] = self.cell_deg;
        let row = (at.lat_deg - self.corner.lat_deg) / tall - 0.5;
        let column = (at.lon_deg - self.corner.lon_deg) / wide - 0.5;
        let last = (SIDE - 1) as f64;
        let within = |place: &f64| (0.0..last).contains(place);
        let (row, column) = Some((row, column)).filter(|(r, c)| within(r) && within(c))?;
        let ft = |row: usize, column: usize| {
            let height = self.heights_ft.get(row * SIDE + column).copied().flatten();
            height.map(f64::from)
        };
        let (south, west) = (row as usize, column as usize);
        let (up, right) = (row.fract(), column.fract());
        let along = |row: usize| Some(ft(row, west)? * (1.0 - right) + ft(row, west + 1)? * right);
        Some(along(south)? * (1.0 - up) + along(south + 1)? * up)
    }
}
