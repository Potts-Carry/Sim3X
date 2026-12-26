//! The advisories a forecaster draws from the survey of the air.
//!
//! The limits are those the weather service issues them by: an advisory for all aircraft
//! or for light ones needs three thousand square miles, and a centre warns of what would
//! deserve one for all aircraft and is smaller.

use sim3x_avionics::earth::LatLon;
use sim3x_avionics::sensed::{Advisory, AdvisoryKind, AirmetKind, Intensity, WeatherProduct};
use sim3x_stations::day_of_month;

use super::Air;
use super::freezing;
use super::report::clock;
use super::survey::{Column, LEVEL_FT, Level, Survey};

/// The least area of an advisory that is no centre's, square nautical miles: three thousand
/// square miles.
const LEAST_NM2: f64 = 3_000.0 / 1.150_78 / 1.150_78;
/// A thunderstorm's echo, decibels.
const STORM_DBZ: f64 = 45.0;
const INSTRUMENT_SM: f64 = 3.0;
const STRONG_WIND_KT: f64 = 30.0;
/// The wind shear that is warned of, knots in two thousand feet.
const SHEAR_KT: f64 = 20.0;
/// How high the ground must stand over its surroundings to be mountains, feet.
const MOUNTAIN_FT: f64 = 1_500.0;
/// The altitude whose wind carries a storm along, as a place among the levels.
const STEERING: usize = 4;

/// What the advisories of one product are drawn from.
type Test = fn(&Column) -> bool;
/// What it says of an area.
type Words = fn(&Area<'_>) -> String;

/// A severity that is warned of: the columns with it, its levels and its words.
type Severe = (Test, fn(&Level) -> bool, &'static str);

/// The advisories sent as `product` for what `survey` found.
pub(super) fn drawn(product: WeatherProduct, survey: &Survey, air: Air<'_>) -> Vec<Advisory> {
    match product {
        WeatherProduct::Airmet => AirmetKind::ALL
            .iter()
            .flat_map(|kind| airmets(*kind, survey, air))
            .collect(),
        WeatherProduct::Sigmet => storms(survey, air, true)
            .chain(severe(survey, air, true))
            .collect(),
        WeatherProduct::CentreAdvisory => storms(survey, air, false)
            .chain(severe(survey, air, false))
            .collect(),
        _ => Vec::new(),
    }
}

fn airmets(kind: AirmetKind, survey: &Survey, air: Air<'_>) -> Vec<Advisory> {
    let (test, words): (Test, Words) = match kind {
        AirmetKind::LowVisibility => (
            |c| c.low_ceiling || c.visibility_sm < INSTRUMENT_SM,
            |_| "CIG BLW 010/VIS BLW 3SM".to_owned(),
        ),
        AirmetKind::MountainObscuration => (is_hidden_mountain, |_| "MTNS OBSC BY CLDS".to_owned()),
        AirmetKind::Turbulence => (
            |c| c.levels.iter().any(|l| rough(l) && !torn(l)),
            |area| format!("MOD TURB {}", area.between(rough)),
        ),
        AirmetKind::Icing => (
            |c| c.levels.iter().any(|l| icy(l) && !iced(l)),
            |area| format!("MOD ICE {}", area.between(icy)),
        ),
        AirmetKind::SurfaceWinds => (
            |c| c.wind_kt >= STRONG_WIND_KT,
            |_| "SUSTAINED SFC WNDS GTR THAN 30KT".to_owned(),
        ),
        AirmetKind::WindShear => (|c| c.shear_kt >= SHEAR_KT, |_| "LLWS EXP".to_owned()),
        AirmetKind::FreezingLevel => return freezing::lines(survey, air),
    };
    let wide = areas(survey, test).into_iter();
    let wide = wide.filter(|area| area.nm2 >= LEAST_NM2);
    wide.map(|area| {
        let (what, until) = (words(&area), until(air, 6));
        let text = format!("G-AIRMET {}: {what}. VALID UNTIL {until}", kind.name());
        area.advisory(AdvisoryKind::Airmet(kind), text)
    })
    .collect()
}

/// The thunderstorms: those of a wide area for all aircraft, the others by the centre.
fn storms<'a>(survey: &'a Survey, air: Air<'a>, wide: bool) -> impl Iterator<Item = Advisory> {
    let areas = areas(survey, is_storm).into_iter();
    let numbered = (1..).zip(areas.filter(move |area| (area.nm2 >= LEAST_NM2) == wide));
    numbered.map(move |(number, area)| {
        let (from, kt) = area.steering();
        let what = format!(
            "AREA TS MOV FROM {from:03.0}{kt:02.0}KT. TOPS TO {}",
            area.tops()
        );
        area.advisory_for_all(wide, number, &format!("{}: {what}", until(air, 2)), true)
    })
}

/// Severe turbulence and ice outside of thunderstorms, which imply both.
fn severe<'a>(survey: &'a Survey, air: Air<'a>, wide: bool) -> impl Iterator<Item = Advisory> {
    let tests: [Severe; 2] = [
        (
            |c| !is_storm(c) && c.levels.iter().any(torn),
            torn,
            "SEV TURB",
        ),
        (
            |c| !is_storm(c) && c.levels.iter().any(iced),
            iced,
            "SEV ICE",
        ),
    ];
    let found = tests.into_iter().flat_map(move |(test, level, what)| {
        let areas = areas(survey, test).into_iter();
        let areas = areas.filter(move |area| (area.nm2 >= LEAST_NM2) == wide);
        areas.map(move |area| (format!("{what} {}", area.between(level)), area))
    });
    let hours = if wide { 4 } else { 2 };
    (1..).zip(found).map(move |(number, (what, area))| {
        area.advisory_for_all(
            wide,
            number,
            &format!("{}: {what}", until(air, hours)),
            false,
        )
    })
}

fn is_storm(column: &Column) -> bool {
    column.echo_dbz >= STORM_DBZ || column.flashes > 0.0
}

fn rough(level: &Level) -> bool {
    level.turbulence >= Intensity::Moderate
}

fn torn(level: &Level) -> bool {
    level.turbulence >= Intensity::Severe
}

fn icy(level: &Level) -> bool {
    level.icing >= Intensity::Moderate
}

fn iced(level: &Level) -> bool {
    level.icing >= Intensity::Severe
}

/// Ground so high that a cloud lies on it.
fn is_hidden_mountain(column: &Column) -> bool {
    column.ground_ft >= MOUNTAIN_FT && column.low_ceiling
}

/// The day, the hour and the minute, `hours` from now, as advisories write them.
pub(super) fn until(air: Air<'_>, hours: i64) -> String {
    let (minutes, [_, _, minute]) = clock(air.utc);
    let then = minutes + hours * 60;
    let (day, hour) = (
        day_of_month(then.div_euclid(1_440)),
        then.div_euclid(60).rem_euclid(24),
    );
    format!("{day:02}{hour:02}{minute:02}Z")
}

/// Cells next to each other in which something was found.
struct Area<'a> {
    columns: Vec<&'a Column>,
    outline: Vec<LatLon>,
    nm2: f64,
}

impl Area<'_> {
    fn advisory(self, kind: AdvisoryKind, text: String) -> Advisory {
        Advisory {
            kind,
            text,
            outline: self.outline,
            height_ft: None,
            age_min: 0.0,
        }
    }

    /// One for all aircraft when the area is `wide`, and else one of the centre.
    fn advisory_for_all(self, wide: bool, number: u32, what: &str, storm: bool) -> Advisory {
        let (kind, name) = match (wide, storm) {
            (true, true) => (AdvisoryKind::Sigmet, "CONVECTIVE SIGMET"),
            (true, false) => (AdvisoryKind::Sigmet, "SIGMET NOVEMBER"),
            (false, true) => (AdvisoryKind::CentreAdvisory, "CWA 1"),
            (false, false) => (AdvisoryKind::CentreAdvisory, "CWA 2"),
        };
        let number = if wide {
            format!(" {number}")
        } else {
            format!("{number:02}")
        };
        self.advisory(kind, format!("{name}{number} VALID UNTIL {what}"))
    }

    /// The altitudes in which `test` finds something, in hundreds of feet.
    fn between(&self, test: impl Fn(&Level) -> bool) -> String {
        let levels = self.columns.iter().flat_map(|column| &column.levels);
        let found = levels.filter(|level| test(level)).map(|l| l.altitude_ft);
        let (low, high) = found.fold((f64::MAX, 0.0_f64), |(low, high), ft| {
            (low.min(ft), high.max(ft))
        });
        let hundreds = |ft: f64| ft / 100.0;
        if low <= LEVEL_FT {
            format!("BLW {:03.0}", hundreds(high))
        } else {
            format!("BTN {:03.0} AND {:03.0}", hundreds(low), hundreds(high))
        }
    }

    /// The highest clouds.
    fn tops(&self) -> String {
        let levels = self.columns.iter().flat_map(|column| &column.levels);
        let cloudy = levels.filter(|level| level.cloudy).map(|l| l.altitude_ft);
        let highest = cloudy.fold(LEVEL_FT, f64::max);
        if highest >= 18_000.0 {
            format!("FL{:03.0}", highest / 100.0)
        } else {
            format!("{:03.0}", highest / 100.0)
        }
    }

    /// The wind that carries the area along, in the middle of it.
    fn steering(&self) -> (f64, f64) {
        let middle = self.columns.get(self.columns.len() / 2);
        let level = middle.and_then(|column| column.levels.get(STEERING));
        level.map_or((0.0, 0.0), |level| {
            let tens = (level.wind.0 / 10.0).round().rem_euclid(36.0) * 10.0;
            (if tens == 0.0 { 360.0 } else { tens }, level.wind.1)
        })
    }
}

/// The areas in which `test` holds, each with its outline.
fn areas(survey: &Survey, test: Test) -> Vec<Area<'_>> {
    let mut left: Vec<Option<&Column>> = survey
        .columns
        .iter()
        .map(|column| column.as_ref().filter(|column| test(column)))
        .collect();
    let mut areas = Vec::new();
    for first in 0..left.len() {
        let mut open = vec![first];
        let mut columns = Vec::new();
        let mut cells = Vec::new();
        while let Some(index) = open.pop() {
            let Some(column) = left.get_mut(index).and_then(Option::take) else {
                continue;
            };
            columns.push(column);
            cells.push(index);
            open.extend(beside(index));
        }
        if !columns.is_empty() {
            areas.push(Area {
                nm2: columns.iter().map(|column| cell_nm2(column.at)).sum(),
                columns,
                outline: outline(survey, &cells),
            });
        }
    }
    areas
}

/// The cells that share a side with cell `index`.
fn beside(index: usize) -> impl Iterator<Item = usize> {
    let (row, column) = (index / Survey::ROW, index % Survey::ROW);
    let sides = [
        (row.checked_sub(1), Some(column)),
        (Some(row + 1), Some(column)),
        (Some(row), column.checked_sub(1)),
        (Some(row), Some(column + 1)),
    ];
    let within = |place: Option<usize>| place.filter(|place| *place < Survey::ROW);
    let places = sides.map(move |(row, column)| Some((within(row)?, within(column)?)));
    let places = places.into_iter().flatten();
    places.map(|(row, column)| row * Survey::ROW + column)
}

fn cell_nm2(at: LatLon) -> f64 {
    let side = super::survey::CELL_DEG * 60.0;
    side * side * at.lat_deg.to_radians().cos()
}

/// A corner of a cell, as a row and a column of the survey's lines.
pub(super) type Corner = [usize; 2];

/// The line around `cells`, which hang together, counterclockwise. What it encloses that is
/// not of them stays inside.
fn outline(survey: &Survey, cells: &[usize]) -> Vec<LatLon> {
    let mut sides = sides(cells);
    // The lowest side has nothing below it, so it is not one of a hole.
    let Some(first) = sides.iter().enumerate().min_by_key(|(_, side)| **side) else {
        return Vec::new();
    };
    let mut next = Some(first.0);
    let mut corners: Vec<Corner> = Vec::new();
    let mut before = [0, 0];
    while let Some(index) = next {
        let (from, to) = sides.swap_remove(index);
        let way = heading(from, to);
        if way != before {
            corners.push(from);
        }
        before = way;
        // Where two cells touch at a corner, the line stays with the one it goes around,
        // which is the turn to the left.
        let onward = sides.iter().enumerate().filter(|(_, side)| side.0 == to);
        let left = onward.max_by_key(|(_, (from, to))| {
            let [up, along] = heading(*from, *to);
            before[1] * up - before[0] * along
        });
        next = left.map(|(index, _)| index);
    }
    corners.into_iter().map(|c| survey.corner(c)).collect()
}

/// Rows and columns a side goes, each one, none or one back.
pub(super) fn heading(from: Corner, to: Corner) -> [i64; 2] {
    let [from_row, from_column] = from.map(|n| n as i64);
    let [row, column] = to.map(|n| n as i64);
    [row - from_row, column - from_column]
}

/// The sides of `cells` with nothing of them beyond, each with the cells on its left.
pub(super) fn sides(cells: &[usize]) -> Vec<(Corner, Corner)> {
    let within = |row: Option<usize>, column: Option<usize>| {
        let place = row.zip(column).filter(|(_, column)| *column < Survey::ROW);
        place.is_some_and(|(row, column)| cells.contains(&(row * Survey::ROW + column)))
    };
    let of_cell = |index: &usize| {
        let (row, column) = (index / Survey::ROW, index % Survey::ROW);
        let [low_left, low_right] = [[row, column], [row, column + 1]];
        let [high_left, high_right] = [[row + 1, column], [row + 1, column + 1]];
        [
            (
                within(row.checked_sub(1), Some(column)),
                (low_left, low_right),
            ),
            (within(Some(row), Some(column + 1)), (low_right, high_right)),
            (within(Some(row + 1), Some(column)), (high_right, high_left)),
            (
                within(Some(row), column.checked_sub(1)),
                (high_left, low_left),
            ),
        ]
    };
    let all = cells.iter().flat_map(of_cell);
    let open = all.filter(|(more, _)| !more);
    open.map(|(_, side)| side).collect()
}
