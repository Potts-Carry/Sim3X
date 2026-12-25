//! How far the aircraft can glide, and the best airport it can reach.

use alloc::string::String;
use alloc::vec::Vec;
use core::cmp::Ordering;
use libm::{cos, floor, sin, sqrt};
use serde::{Deserialize, Serialize};

use crate::aircraft::Aircraft;
use crate::earth::{FEET_PER_NM, LatLon, wrap_180, wrap_360};
use crate::navdata::{Airport, NavDb, NavPoint, Obstacle, PointKind, Runway, RunwayEnd};
use crate::sensed::Metar;

use super::flight::Wind;

#[cfg(test)]
mod tests;

/// Directions the ring is worked out in.
const DIRECTIONS: u16 = 36;
/// Distance between two looks at the terrain, nautical miles.
const STEP_NM: f64 = 0.5;
/// Farthest glide looked at, nautical miles.
const FARTHEST_NM: f64 = 60.0;
/// Airports weighed.
const CANDIDATES: usize = 12;
/// Height over the airport that leaves room for a circuit, feet.
const AMPLE_FT: f64 = 1_000.0;
/// The least ceiling, feet, and visibility, statute miles, of marginal visual flight.
const MARGINAL_CEILING_FT: f64 = 1_000.0;
const MARGINAL_SM: f64 = 3.0;
/// How fast the aircraft is turned toward the airport, degrees a second.
const TURN_DEG_S: f64 = 3.0;

/// The glide.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Glide {
    /// Where a glide in each direction meets the ground, clockwise from north.
    pub ring: Vec<LatLon>,
    /// The best airport within reach.
    pub best: Option<NavPoint>,
    /// The runway to land on there.
    pub runway: Option<LandingRunway>,
}

/// The runway of an airport that a glide is to end on.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LandingRunway {
    /// The designator of the end that lies into the wind.
    pub ident: String,
    /// Length, feet.
    pub length_ft: f64,
    /// Width, feet.
    pub width_ft: f64,
    /// Whether it is paved.
    pub hard: bool,
}

/// Where a glide starts.
#[derive(Debug, Clone, Copy)]
pub(super) struct Start {
    pub(super) at: LatLon,
    pub(super) altitude_ft: f64,
    /// The way the aircraft flies, true degrees.
    pub(super) track_deg: f64,
    pub(super) wind: Option<Wind>,
}

/// What a landing is chosen by besides the glide: the aircraft, the database, and the
/// reports that are not too old.
#[derive(Clone, Copy)]
pub(super) struct Known<'a> {
    pub(super) aircraft: &'a Aircraft,
    pub(super) db: &'a dyn NavDb,
    pub(super) reports: &'a [Metar],
}

impl Start {
    /// Distance flown over the ground for each nautical mile flown through the air,
    /// going toward the true course `course_deg`.
    fn ground_share(&self, aircraft: &Aircraft, course_deg: f64) -> f64 {
        let Some(wind) = self.wind else { return 1.0 };
        let course = course_deg.to_radians();
        let along = wind.toward_north_kt * cos(course) + wind.toward_east_kt * sin(course);
        let across = wind.toward_east_kt * cos(course) - wind.toward_north_kt * sin(course);
        let speed = aircraft.glide_kt;
        let forward = sqrt((speed * speed - across * across).max(0.0));
        ((forward + along) / speed).max(0.0)
    }

    /// Altitude left after gliding `nm` over the ground toward `course_deg`, feet.
    fn altitude_after(&self, aircraft: &Aircraft, course_deg: f64, nm: f64) -> f64 {
        let share = self.ground_share(aircraft, course_deg);
        if share < 0.05 {
            return f64::NEG_INFINITY;
        }
        self.altitude_ft - nm * FEET_PER_NM / (aircraft.glide_ratio * share)
    }

    /// Height the turn from the way the aircraft flies toward `course_deg` costs, feet.
    fn turn_costs_ft(&self, aircraft: &Aircraft, course_deg: f64) -> f64 {
        let seconds = wrap_180(course_deg - self.track_deg).abs() / TURN_DEG_S;
        let nm = aircraft.glide_kt * seconds / 3_600.0;
        nm * FEET_PER_NM / aircraft.glide_ratio
    }
}

/// The ground and what stands on it, round where the glide starts.
struct Below<'a> {
    start: Start,
    aircraft: &'a Aircraft,
    db: &'a dyn NavDb,
    reports: &'a [Metar],
    obstacles: Vec<Ahead>,
}

/// An obstacle as it lies from where the glide starts.
#[derive(Debug, Clone, Copy)]
struct Ahead {
    course_deg: f64,
    nm: f64,
    top_ft: f64,
}

impl Ahead {
    fn seen_from(at: LatLon, obstacle: &Obstacle) -> Self {
        Self {
            course_deg: at.course_deg(obstacle.at),
            nm: at.distance_nm(obstacle.at),
            top_ft: obstacle.top_msl_ft,
        }
    }
}

impl Glide {
    /// Works the glide out from `start`.
    pub(super) fn from(start: Start, known: Known<'_>) -> Self {
        let Known {
            aircraft,
            db,
            reports,
        } = known;
        let mut below = Below {
            start,
            aircraft,
            db,
            reports,
            obstacles: Vec::new(),
        };
        // Only what stands where the glide passes over open ground can end it.
        let open = (0..DIRECTIONS).map(|index| below.reach_nm(direction(index)));
        let farthest = open.fold(0.0, f64::max);
        let obstacles = db.obstacles(start.at, farthest);
        let seen = |obstacle| Ahead::seen_from(start.at, obstacle);
        below.obstacles = obstacles.iter().map(seen).collect();
        let ring = (0..DIRECTIONS)
            .map(|index| {
                let course = direction(index);
                start.at.moved(course, below.reach_nm(course))
            })
            .collect();
        let (best, runway) = below.best_airport().unzip();
        Self { ring, best, runway }
    }
}

/// The course of one of the directions the ring is worked out in.
fn direction(index: u16) -> f64 {
    f64::from(index) * 360.0 / f64::from(DIRECTIONS)
}

/// The direction of the ring nearest to `course_deg`.
fn nearest_direction(course_deg: f64) -> f64 {
    let apart = 360.0 / f64::from(DIRECTIONS);
    wrap_360(floor(course_deg / apart + 0.5) * apart)
}

impl Below<'_> {
    /// How far a glide toward `course_deg` goes before the ground, or before an obstacle on
    /// the way that it does not clear.
    fn reach_nm(&self, course_deg: f64) -> f64 {
        let start = self.start;
        let mut nm = 0.0;
        while nm < FARTHEST_NM {
            let next = nm + STEP_NM;
            let ground = self
                .db
                .terrain_ft(start.at.moved(course_deg, next))
                .unwrap_or(0.0);
            if start.altitude_after(self.aircraft, course_deg, next) <= ground {
                break;
            }
            nm = next;
        }
        let half = 180.0 / f64::from(DIRECTIONS);
        let ahead = self.obstacles.iter().filter(|obstacle| {
            let height = start.altitude_after(self.aircraft, course_deg, obstacle.nm);
            wrap_180(obstacle.course_deg - course_deg).abs() <= half && height <= obstacle.top_ft
        });
        ahead.map(|obstacle| obstacle.nm).fold(nm, f64::min)
    }

    /// The best airport the glide reaches, and its runway.
    fn best_airport(&self) -> Option<(NavPoint, LandingRunway)> {
        let start = self.start;
        self.db
            .nearest(PointKind::Airport, start.at, CANDIDATES)
            .into_iter()
            .filter_map(|point| {
                let course = start.at.course_deg(point.at);
                let nm = start.at.distance_nm(point.at);
                let arrival = start.altitude_after(self.aircraft, course, nm)
                    - start.turn_costs_ft(self.aircraft, course);
                let above = arrival - point.elevation_ft?;
                let within = self.reach_nm(nearest_direction(course)) + STEP_NM >= nm;
                let airport = self.db.airport(&point.ident)?;
                let runway = longest(&airport)?;
                let mut reports = self.reports.iter();
                let report = reports.find(|report| report.ident == point.ident);
                let wind = report.and_then(reported_wind).or(start.wind);
                let merit = Merit {
                    seen: report.is_none_or(is_seen),
                    ..Merit::of(runway, above, wind)
                };
                let landing = into_wind(runway, wind);
                (above > 0.0 && within).then_some((merit, (point, landing)))
            })
            .max_by(|(a, _), (b, _)| a.against(b))
            .map(|(_, best)| best)
    }
}

/// Whether a field with this report can be found by looking out: neither the ceiling nor
/// the visibility is below those of marginal visual flight.
fn is_seen(report: &Metar) -> bool {
    report.ceiling_ft.is_none_or(|ft| ft >= MARGINAL_CEILING_FT)
        && report.visibility_sm.is_none_or(|sm| sm >= MARGINAL_SM)
}

/// The wind on the ground, unless it blows from anywhere.
fn reported_wind(report: &Metar) -> Option<Wind> {
    let toward = (report.wind_deg? + 180.0).to_radians();
    Some(Wind {
        toward_north_kt: report.wind_kt * cos(toward),
        toward_east_kt: report.wind_kt * sin(toward),
    })
}

/// The longest paved runway, or the longest of all where none is.
fn longest(airport: &Airport) -> Option<&Runway> {
    airport.runways.iter().max_by(|a, b| {
        let paved = a.surface.is_hard().cmp(&b.surface.is_hard());
        paved.then(a.length_ft.total_cmp(&b.length_ft))
    })
}

/// How much of `wind` blows against an aircraft that lands on `end`, knots.
fn head_wind_kt(end: &RunwayEnd, wind: Option<Wind>) -> f64 {
    wind.map_or(0.0, |wind| {
        cos(wrap_180(end.course_deg - wind.from_deg()).to_radians()) * wind.speed_kt()
    })
}

/// `runway` toward the end that lies into the wind.
fn into_wind(runway: &Runway, wind: Option<Wind>) -> LandingRunway {
    let [first, second] = &runway.ends;
    let end = if head_wind_kt(second, wind) > head_wind_kt(first, wind) {
        second
    } else {
        first
    };
    LandingRunway {
        ident: end.ident.clone(),
        length_ft: runway.length_ft,
        width_ft: runway.width_ft,
        hard: runway.surface.is_hard(),
    }
}

/// What speaks for an airport, what counts most first.
#[derive(Debug, Clone, Copy)]
struct Merit {
    /// No report says that it lies in instrument weather.
    seen: bool,
    /// The aircraft arrives with height for a circuit.
    ample: bool,
    /// Its longest runway is paved.
    hard: bool,
    length_ft: f64,
    /// How far that runway points into the wind, knots of head wind.
    head_wind_kt: f64,
}

impl Merit {
    fn of(runway: &Runway, above_ft: f64, wind: Option<Wind>) -> Self {
        let ends = runway.ends.iter().map(|end| head_wind_kt(end, wind));
        Self {
            seen: true,
            ample: above_ft >= AMPLE_FT,
            hard: runway.surface.is_hard(),
            length_ft: runway.length_ft,
            head_wind_kt: ends.fold(0.0, f64::max),
        }
    }

    fn against(&self, other: &Self) -> Ordering {
        let seen = self.seen.cmp(&other.seen);
        seen.then(self.ample.cmp(&other.ample))
            .then(self.hard.cmp(&other.hard))
            .then(self.length_ft.total_cmp(&other.length_ft))
            .then(self.head_wind_kt.total_cmp(&other.head_wind_kt))
    }
}
