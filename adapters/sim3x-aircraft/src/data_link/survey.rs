//! The survey of the air that the forecasts and the advisories are made of: a column of it
//! over every cell of a grid of the ground.

use sim_atmosphere::{AtmosphereSample, IcingRegime};
use sim_geo::{Geodetic, egm96_undulation_m};
use sim3x_avionics::earth::{FEET_PER_METRE, LatLon};
use sim3x_avionics::sensed::{Intensity, WeatherGrid, WeatherSlice};
use sim3x_stations::{FARTHEST_SM, KNOTS_PER_M_S, METRES_PER_MILE};

use super::Air;
use super::report::{FREEZING_K, MAST_M, wind_of};
use super::scan::CLOUD_KG_M3;

/// Cells in a row, and rows.
const COLUMNS: u16 = 16;
/// Width and height of a cell, degrees.
pub(super) const CELL_DEG: f64 = 0.25;
/// Columns in a piece.
const PIECE: usize = 2;
/// How far the altitudes of a forecast are apart, feet, and how many there are.
pub(super) const LEVEL_FT: f64 = 2_000.0;
pub(super) const LEVELS: usize = 12;
/// A lower ceiling than this asks for instruments, feet above the ground.
const LOW_CEILING_FT: f64 = 1_000.0;
/// Where the wind over the ground is compared with that at the mast, feet.
const SHEAR_FT: f64 = 2_000.0;

/// The air over one cell.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Column {
    /// The middle of the cell.
    pub(super) at: LatLon,
    /// Terrain, feet.
    pub(super) ground_ft: f64,
    /// There is a ceiling below a thousand feet.
    pub(super) low_ceiling: bool,
    /// Visibility at the ground, statute miles.
    pub(super) visibility_sm: f64,
    /// The wind at the mast, knots.
    pub(super) wind_kt: f64,
    /// How much the wind changes in the lowest two thousand feet, knots.
    pub(super) shear_kt: f64,
    /// The strongest echo of the radars, decibels.
    pub(super) echo_dbz: f64,
    /// Lightning flashes in a minute.
    pub(super) flashes: f64,
    /// The lowest height at which water freezes, feet: that of the ground where it does so
    /// there, and without end where it does so above the forecast.
    pub(super) freezing_ft: f64,
    /// The altitudes of the forecast, the lowest first.
    pub(super) levels: Vec<Level>,
}

/// The air at one altitude of a column.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Level {
    pub(super) altitude_ft: f64,
    pub(super) cloudy: bool,
    pub(super) turbulence: Intensity,
    pub(super) icing: Intensity,
    /// Large drops below freezing are likely.
    pub(super) large_drops: bool,
    /// Where the wind comes from, true degrees, and its speed, knots.
    pub(super) wind: (f64, f64),
}

/// The survey, partly received.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Survey {
    south_west: LatLon,
    /// The southern row first; none where nothing is known of the air.
    pub(super) columns: Vec<Option<Column>>,
}

impl Survey {
    /// Columns in a row of the survey.
    pub(super) const ROW: usize = COLUMNS as usize;

    /// The survey of the air around `at`. Its cells are fixed to the ground.
    pub(super) fn around(at: LatLon) -> Self {
        let half = f64::from(COLUMNS / 2);
        let corner = |deg: f64| ((deg / CELL_DEG).floor() - half) * CELL_DEG;
        Self {
            south_west: LatLon::new(corner(at.lat_deg), corner(at.lon_deg)),
            columns: Vec::with_capacity(Self::ROW * Self::ROW),
        }
    }

    /// Receives one piece, and says whether it was the last.
    pub(super) fn receive(&mut self, air: Air<'_>) -> bool {
        let begin = self.columns.len();
        let end = (begin + PIECE).min(Self::ROW * Self::ROW);
        for index in begin..end {
            let middle = |cells: usize| (cells as f64 + 0.5) * CELL_DEG;
            let at = LatLon::new(
                self.south_west.lat_deg + middle(index / Self::ROW),
                self.south_west.lon_deg + middle(index % Self::ROW),
            );
            self.columns.push(column(at, air));
        }
        end == Self::ROW * Self::ROW
    }

    /// Where the lines before `row` and `column` cross.
    pub(super) fn corner(&self, [row, column]: [usize; 2]) -> LatLon {
        LatLon::new(
            self.south_west.lat_deg + row as f64 * CELL_DEG,
            self.south_west.lon_deg + column as f64 * CELL_DEG,
        )
    }

    /// The forecast of what `severity` reads from a level, an altitude at a time.
    pub(super) fn slices(&self, severity: impl Fn(&Level) -> Intensity) -> Vec<WeatherSlice> {
        let slice = |place: usize| {
            let level = |column: &Option<Column>| {
                let level = column.as_ref()?.levels.get(place)?;
                Some(severity(level).level())
            };
            let levels = self.columns.iter();
            WeatherSlice {
                altitude_ft: altitude_ft(place),
                severity: WeatherGrid {
                    south_west: self.south_west,
                    cell_lon_deg: CELL_DEG,
                    cell_lat_deg: CELL_DEG,
                    columns: COLUMNS,
                    levels: levels
                        .map(|column| level(column).unwrap_or(WeatherGrid::NOT_COVERED))
                        .collect(),
                    age_min: 0.0,
                },
                large_drops: Vec::new(),
            }
        };
        (0..LEVELS).map(slice).collect()
    }

    /// Where large drops are likely at the altitude in `place`.
    pub(super) fn large_drops(&self, place: usize) -> Vec<LatLon> {
        let known = self.columns.iter().flatten();
        let likely = known.filter(|column| {
            let level = column.levels.get(place);
            level.is_some_and(|level| level.large_drops)
        });
        likely.map(|column| column.at).collect()
    }
}

fn altitude_ft(place: usize) -> f64 {
    (place as f64 + 1.0) * LEVEL_FT
}

/// The air over `at`, unless nothing is known of it.
fn column(at: LatLon, air: Air<'_>) -> Option<Column> {
    let ground_ft = air.db.terrain_ft(at).unwrap_or(0.0).max(0.0);
    let place = Geodetic::from_degrees(at.lat_deg, at.lon_deg, 0.0);
    let geoid_m = egm96_undulation_m(place.lat_rad, place.lon_rad);
    let sample = |altitude_ft: f64| {
        let height_m = geoid_m + altitude_ft / FEET_PER_METRE;
        air.field
            .sample(&Geodetic { height_m, ..place }, air.utc)
            .ok()
    };
    let ground = sample(ground_ft + MAST_M * FEET_PER_METRE)?;
    let low = [0.5, 0.95].map(|part| sample(ground_ft + part * LOW_CEILING_FT));
    let above = sample(ground_ft + SHEAR_FT)?;
    let mut levels = Vec::with_capacity(LEVELS);
    let mut echo_dbz = ground.weather.radar_reflectivity_dbz;
    let mut flashes = ground.weather.lightning_flash_rate_per_min;
    let mut warmth = vec![[ground_ft, ground.temperature_k]];
    for altitude_ft in (0..LEVELS).map(altitude_ft) {
        let aloft = sample(altitude_ft.max(ground_ft))?;
        echo_dbz = echo_dbz.max(aloft.weather.radar_reflectivity_dbz);
        flashes = flashes.max(aloft.weather.lightning_flash_rate_per_min);
        if altitude_ft > ground_ft {
            warmth.push([altitude_ft, aloft.temperature_k]);
        }
        levels.push(level(altitude_ft, &aloft, altitude_ft <= ground_ft));
    }
    let shear = above.wind_ned_m_s - ground.wind_ned_m_s;
    Some(Column {
        at,
        ground_ft,
        low_ceiling: low.iter().flatten().any(is_cloudy),
        visibility_sm: reported_sm(ground.weather.visibility_m),
        wind_kt: wind_of(&ground).1,
        shear_kt: shear.x.hypot(shear.y) * KNOTS_PER_M_S,
        echo_dbz,
        flashes,
        freezing_ft: freezing_ft(&warmth),
        levels,
    })
}

/// The lowest height at which water freezes among heights with their temperatures, `warmth`.
fn freezing_ft(warmth: &[[f64; 2]]) -> f64 {
    let Some(first) = warmth.iter().position(|[_, kelvin]| *kelvin <= FREEZING_K) else {
        return f64::INFINITY;
    };
    let below = first.checked_sub(1).and_then(|index| warmth.get(index));
    match (below, warmth.get(first)) {
        (Some([low_ft, warm]), Some([high_ft, cold])) => {
            let part = (warm - FREEZING_K) / (warm - cold);
            low_ft + part * (high_ft - low_ft)
        }
        (None, Some([ground_ft, _])) => *ground_ft,
        _ => f64::INFINITY,
    }
}

fn level(altitude_ft: f64, sample: &AtmosphereSample, in_the_ground: bool) -> Level {
    let weather = &sample.weather;
    let of = |severity: Intensity| {
        if in_the_ground {
            Intensity::Negligible
        } else {
            severity
        }
    };
    Level {
        altitude_ft,
        cloudy: is_cloudy(sample) && !in_the_ground,
        turbulence: of(turbulence(weather.turbulence_edr)),
        icing: of(icing(weather.icing_severity)),
        large_drops: weather.icing_regime == IcingRegime::SupercooledLargeDroplet && !in_the_ground,
        wind: wind_of(sample),
    }
}

/// A visibility as reports give it, in quarters of a statute mile.
fn reported_sm(metres: f64) -> f64 {
    let quarters = (metres / METRES_PER_MILE * 4.0).round();
    (quarters / 4.0).min(FARTHEST_SM)
}

pub(super) fn is_cloudy(sample: &AtmosphereSample) -> bool {
    sample.weather.liquid_water_content_kg_m3 > CLOUD_KG_M3
}

/// How severe turbulence of a dissipation rate is for a light aircraft, by the limits of
/// the graphical turbulence guidance of the weather service.
pub(super) fn turbulence(edr: f64) -> Intensity {
    match edr {
        edr if edr >= 0.64 => Intensity::Extreme,
        edr if edr >= 0.36 => Intensity::Severe,
        edr if edr >= 0.16 => Intensity::Moderate,
        edr if edr >= 0.13 => Intensity::Light,
        _ => Intensity::Negligible,
    }
}

/// How severe ice of an index from zero to one is, by the limits of the current icing
/// product of the weather service.
pub(super) fn icing(index: f64) -> Intensity {
    match index {
        index if index >= 0.7 => Intensity::Severe,
        index if index >= 0.375 => Intensity::Moderate,
        index if index >= 0.175 => Intensity::Light,
        index if index >= 0.01 => Intensity::Trace,
        _ => Intensity::Negligible,
    }
}
