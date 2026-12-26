//! One product on its way: where the simulator is asked for it, and what becomes of its answers.

use sim3x_avionics::earth::LatLon;
use sim3x_avionics::navdata::{NavDb, NavPoint};
use sim3x_avionics::sensed::{Aloft, AloftStation, Weather, WeatherGrid, WeatherProduct};
use sim3x_stations::reporting;

use super::{Answer, Place};

/// Places with winds aloft in a row, and rows.
const PLACES: u8 = 3;
/// How far they are apart, degrees.
const APART_DEG: f64 = 0.8;
/// How far the altitudes are apart, feet, and how many there are above the surface: those that
/// the panel offers.
const LEVEL_FT: f64 = 3_000.0;
const LEVELS: u8 = 14;

/// Cells with the tops of the clouds in a row, and rows.
const COLUMNS: u8 = 8;
/// Width and height of a cell, degrees.
const CELL_DEG: f64 = 0.25;
/// Tops above this are given as this, feet. The panel tells no higher ones apart.
const HIGHEST_TOP_FT: f64 = 60_000.0;

/// What the air at a place is asked for.
#[derive(Debug, Clone, PartialEq)]
enum Purpose {
    /// The report of an airport.
    Report(Box<NavPoint>),
    /// The wind and the temperature at an altitude, feet; zero is the surface.
    Level(f64),
    /// The top of the clouds over the cell with this number.
    Top(usize),
}

/// A question to the simulator.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Question {
    pub(super) place: Place,
    purpose: Purpose,
}

/// A product partly received.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Round {
    pub(super) product: WeatherProduct,
    /// What is still to be asked, the first of it last.
    waiting: Vec<Question>,
    /// What came of it.
    got: Weather,
    was_asked: bool,
    /// The simulator knew the air at one place at least.
    is_known: bool,
}

impl Round {
    /// Begins to receive `product` at `at`.
    pub(super) fn begin(product: WeatherProduct, at: LatLon, db: &dyn NavDb) -> Self {
        let mut got = Weather::default();
        let mut waiting = match product {
            WeatherProduct::Aloft => winds(at, db),
            WeatherProduct::CloudTops => {
                let grid = uncovered(at);
                let questions = tops(&grid);
                got.cloud_tops = Some(grid);
                questions
            }
            _ => reports(at, db),
        };
        waiting.reverse();
        Self {
            product,
            waiting,
            got,
            was_asked: false,
            is_known: false,
        }
    }

    /// What to ask next, unless everything was.
    pub(super) fn ask(&mut self) -> Option<Question> {
        let question = self.waiting.pop()?;
        self.was_asked = true;
        Some(question)
    }

    /// Takes the answer to `question`, and says whether the simulator knows the air there.
    pub(super) fn take(&mut self, question: Question, answer: Answer, utc_s: f64) -> bool {
        let Some(reading) = answer.reading else {
            return false;
        };
        self.is_known = true;
        match question.purpose {
            Purpose::Report(station) => self.got.metars.push(reading.report(&station, utc_s)),
            Purpose::Level(altitude_ft) => {
                let level = Aloft {
                    altitude_ft,
                    from_deg: reading.wind_from_deg,
                    speed_kt: reading.wind_kt,
                    temperature_c: reading.temperature_c,
                };
                let at = question.place.at;
                let stations = &mut self.got.aloft.of;
                match stations.last_mut().filter(|station| station.at == at) {
                    Some(station) => station.levels.push(level),
                    None => stations.push(AloftStation {
                        at,
                        levels: vec![level],
                    }),
                }
            }
            Purpose::Top(index) => {
                let grid = self.got.cloud_tops.as_mut();
                if let Some(cell) = grid.and_then(|grid| grid.levels.get_mut(index)) {
                    let top_ft = answer.cloud_top_ft.unwrap_or_default();
                    let top_ft = top_ft.clamp(0.0, HIGHEST_TOP_FT);
                    *cell = (top_ft / Weather::TOPS_STEP_FT) as u8;
                }
            }
        }
        true
    }

    /// Puts what came in the place of what is `held` of the product, and says whether the
    /// simulator knows its air here. If it does not, what is held only grows old. None when there
    /// was no place to ask for.
    pub(super) fn keep(self, held: &mut Option<Weather>) -> Option<bool> {
        if self.is_known {
            let held = held.get_or_insert_default();
            match self.product {
                WeatherProduct::Aloft => held.aloft = self.got.aloft,
                WeatherProduct::CloudTops => held.cloud_tops = self.got.cloud_tops,
                _ => held.metars = self.got.metars,
            }
        }
        self.was_asked.then_some(self.is_known)
    }
}

/// The airports around `at` that report and whose height is known, the nearest first.
fn reports(at: LatLon, db: &dyn NavDb) -> Vec<Question> {
    let question = |station: NavPoint| {
        Some(Question {
            place: Place::on_mast(station.at, station.elevation_ft?),
            purpose: Purpose::Report(Box::new(station)),
        })
    };
    let stations = reporting(at, db).into_iter();
    stations.filter_map(question).collect()
}

/// The places around `at` with their altitudes, the lowest first. They are fixed to the ground.
/// Where the height of the ground is not known, neither is the air at the surface.
fn winds(at: LatLon, db: &dyn NavDb) -> Vec<Question> {
    let along = |deg: f64| {
        let first = (deg / APART_DEG).round() - f64::from(PLACES / 2);
        (0..PLACES).map(move |index| (first + f64::from(index)) * APART_DEG)
    };
    let places = along(at.lat_deg).flat_map(|lat| along(at.lon_deg).map(move |lon| (lat, lon)));
    let over = |at: LatLon| {
        let ground_ft = db.terrain_ft(at);
        let surface = ground_ft.map(|ground_ft| Question {
            place: Place::on_mast(at, ground_ft),
            purpose: Purpose::Level(0.0),
        });
        let above = (1..=LEVELS)
            .map(|level| f64::from(level) * LEVEL_FT)
            .filter(move |ft| ground_ft.is_none_or(|ground_ft| *ft > ground_ft))
            .map(move |altitude_ft| Question {
                place: Place::in_free_air(at, altitude_ft),
                purpose: Purpose::Level(altitude_ft),
            });
        surface.into_iter().chain(above)
    };
    places
        .filter_map(|(lat, lon)| on_earth(lat, lon))
        .flat_map(over)
        .collect()
}

/// A grid around `at`, fixed to the ground, of which nothing is known yet.
fn uncovered(at: LatLon) -> WeatherGrid {
    let corner = |deg: f64| ((deg / CELL_DEG).floor() - f64::from(COLUMNS / 2)) * CELL_DEG;
    let cells = usize::from(COLUMNS) * usize::from(COLUMNS);
    WeatherGrid {
        south_west: LatLon::new(corner(at.lat_deg), corner(at.lon_deg)),
        cell_lon_deg: CELL_DEG,
        cell_lat_deg: CELL_DEG,
        columns: u16::from(COLUMNS),
        levels: vec![WeatherGrid::NOT_COVERED; cells],
        age_min: 0.0,
    }
}

/// The middles of the cells of `grid`.
fn tops(grid: &WeatherGrid) -> Vec<Question> {
    let columns = usize::from(COLUMNS);
    let middle = |cells: usize| (cells as f64 + 0.5) * CELL_DEG;
    let question = |index: usize| {
        let at = on_earth(
            grid.south_west.lat_deg + middle(index / columns),
            grid.south_west.lon_deg + middle(index % columns),
        )?;
        Some(Question {
            // The clouds are the same at whatever height they are asked for.
            place: Place::in_free_air(at, 0.0),
            purpose: Purpose::Top(index),
        })
    };
    (0..grid.levels.len()).filter_map(question).collect()
}

/// The place there, also beyond the date line. None beyond a pole.
fn on_earth(lat_deg: f64, lon_deg: f64) -> Option<LatLon> {
    let at = LatLon::new(lat_deg, (lon_deg + 180.0).rem_euclid(360.0) - 180.0);
    at.is_on_earth().then_some(at)
}
