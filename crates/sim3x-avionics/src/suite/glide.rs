//! How far the aircraft can glide, and the best airport it can reach.

use alloc::string::String;
use alloc::vec::Vec;
use core::cmp::Ordering;
use libm::{cos, sin, sqrt};
use serde::{Deserialize, Serialize};

use crate::aircraft::{Aircraft, GlideLimits};
use crate::earth::{FEET_PER_NM, LatLon, wrap_180};
use crate::navdata::{
    Airport, NavDb, NavPoint, Obstacle, Runway, RunwayEnd, RunwaySurface, Site, Surface, Usage,
};
use crate::sensed::Metar;

use super::flight::Wind;

mod named;
#[cfg(test)]
mod tests;

/// Directions the ring is worked out in.
const DIRECTIONS: u16 = 36;
/// Distance between two looks at the terrain, nautical miles.
const STEP_NM: f64 = 0.5;
/// Farthest glide looked at, nautical miles.
const FARTHEST_NM: f64 = 60.0;
/// An identifier that leads to an airport farther away than this, nautical miles, belongs to
/// another one too: its frequencies and runways would be the wrong ones.
const SAME_AIRPORT_NM: f64 = 5.0;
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

/// The runway of an airport that a glide is to end on. Of some airports the database has no
/// more than its length.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LandingRunway {
    /// The designator of the end that lies into the wind.
    pub ident: Option<String>,
    /// The designators of both ends, `09-27`.
    pub ends: Option<String>,
    /// Length, feet.
    pub length_ft: f64,
    /// Width, feet.
    pub width_ft: Option<f64>,
    /// Whether it is paved.
    pub hard: Option<bool>,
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

/// How the aircraft glides.
#[derive(Debug, Clone, Copy)]
pub(super) struct Performance {
    /// Its airspeed, knots.
    kt: f64,
    /// How far it comes for the height it loses.
    ratio: f64,
}

impl Performance {
    /// As the aircraft is configured.
    pub(super) const fn of(aircraft: &Aircraft) -> Self {
        Self {
            kt: aircraft.glide_kt,
            ratio: aircraft.glide_ratio,
        }
    }
}

/// What a landing is chosen by besides the place: how the aircraft glides, the database, and
/// the reports that are not too old.
#[derive(Clone, Copy)]
pub(super) struct Known<'a> {
    pub(super) glides: Performance,
    pub(super) limits: GlideLimits,
    pub(super) db: &'a dyn NavDb,
    pub(super) reports: &'a [Metar],
}

impl Start {
    /// Distance flown over the ground for each nautical mile flown through the air,
    /// going toward the true course `course_deg`.
    fn ground_share(&self, glides: Performance, course_deg: f64) -> f64 {
        let Some(wind) = self.wind else { return 1.0 };
        let course = course_deg.to_radians();
        let along = wind.toward_north_kt * cos(course) + wind.toward_east_kt * sin(course);
        let across = wind.toward_east_kt * cos(course) - wind.toward_north_kt * sin(course);
        let speed = glides.kt;
        let forward = sqrt((speed * speed - across * across).max(0.0));
        ((forward + along) / speed).max(0.0)
    }

    /// Altitude left after gliding `nm` over the ground toward `course_deg`, feet.
    fn altitude_after(&self, glides: Performance, course_deg: f64, nm: f64) -> f64 {
        let share = self.ground_share(glides, course_deg);
        if share < 0.05 {
            return f64::NEG_INFINITY;
        }
        self.altitude_ft - nm * FEET_PER_NM / (glides.ratio * share)
    }

    /// Height the turn from the way the aircraft flies toward `course_deg` costs, feet.
    fn turn_costs_ft(&self, glides: Performance, course_deg: f64) -> f64 {
        let seconds = wrap_180(course_deg - self.track_deg).abs() / TURN_DEG_S;
        let nm = glides.kt * seconds / 3_600.0;
        nm * FEET_PER_NM / glides.ratio
    }
}

/// How far the aircraft gets from where the glide starts.
struct Reach<'a> {
    start: Start,
    known: Known<'a>,
    /// The way over the ground in each direction of the ring, nautical miles.
    nm: Vec<f64>,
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
        let reach = Reach::of(start, known);
        let (best, runway) = reach.best_airport().unzip();
        let ring = reach.ring();
        Self { ring, best, runway }
    }

    /// Works out the glide that is being flown from `start` at the `measured` ratio, and the
    /// height left over the airport it is flown to, feet, while that is within reach. The
    /// ring is that of the glide as it is; the best airport is within reach of the one the
    /// aircraft is configured for too.
    pub(super) fn flown(
        start: Start,
        known: Known<'_>,
        measured: f64,
        to: Option<&NavPoint>,
    ) -> (Self, Option<f64>) {
        let glides = Performance {
            ratio: measured,
            ..known.glides
        };
        let reach = Reach::of(start, Known { glides, ..known });
        let left_ft = to.and_then(|airport| reach.left_ft(airport));
        let best = if measured <= known.glides.ratio {
            reach.best_airport()
        } else {
            Reach::of(start, known).best_airport()
        };
        let (best, runway) = best.unzip();
        let ring = reach.ring();
        (Self { ring, best, runway }, left_ft)
    }
}

/// The course of one of the directions the ring is worked out in.
fn direction(index: u16) -> f64 {
    f64::from(index) * 360.0 / f64::from(DIRECTIONS)
}

/// How far a glide toward `course_deg` goes before the ground, or before ground nobody knows
/// the height of.
fn over_ground_nm(start: Start, known: Known<'_>, course_deg: f64) -> f64 {
    let mut nm = 0.0;
    while nm < FARTHEST_NM {
        let next = nm + STEP_NM;
        let below = start.at.moved(course_deg, next);
        let arrival = start.altitude_after(known.glides, course_deg, next);
        let ground = known.db.terrain_ft(below);
        if ground.is_none_or(|ground| arrival <= ground) {
            break;
        }
        nm = next;
    }
    nm
}

impl<'a> Reach<'a> {
    /// The ground ends the glide, or an obstacle on the way that it does not clear.
    fn of(start: Start, known: Known<'a>) -> Self {
        let open = (0..DIRECTIONS).map(|index| over_ground_nm(start, known, direction(index)));
        let mut nm: Vec<f64> = open.collect();
        // Only what stands where the glide passes over open ground can end it.
        let farthest = nm.iter().copied().fold(0.0, f64::max);
        let obstacles = known.db.obstacles(start.at, farthest);
        let seen = |obstacle| Ahead::seen_from(start.at, obstacle);
        let obstacles: Vec<Ahead> = obstacles.iter().map(seen).collect();
        let half = 180.0 / f64::from(DIRECTIONS);
        for (index, nm) in (0..DIRECTIONS).zip(&mut nm) {
            let course = direction(index);
            let ahead = obstacles.iter().filter(|obstacle| {
                let height = start.altitude_after(known.glides, course, obstacle.nm);
                wrap_180(obstacle.course_deg - course).abs() <= half && height <= obstacle.top_ft
            });
            *nm = ahead.map(|obstacle| obstacle.nm).fold(*nm, f64::min);
        }
        Self { start, known, nm }
    }

    /// Where the glide in each direction ends; no ring where it goes nowhere.
    fn ring(&self) -> Vec<LatLon> {
        if self.nm.iter().all(|nm| *nm <= 0.0) {
            return Vec::new();
        }
        let ends = (0..DIRECTIONS).zip(&self.nm);
        let ring = ends.map(|(index, nm)| self.start.at.moved(direction(index), *nm));
        ring.collect()
    }

    /// The best airport the glide reaches, and its runway. Every airport as near as the
    /// farthest part of the ring is weighed: any number of small fields can lie nearer than
    /// the one to go to.
    fn best_airport(&self) -> Option<(NavPoint, LandingRunway)> {
        let farthest = self.nm.iter().copied().fold(0.0, f64::max) + STEP_NM;
        let airports = self.known.db.landings_within(self.start.at, farthest);
        let landings = airports.into_iter().filter_map(|point| self.landing(point));
        // Of two that are alike the nearer one, which comes first.
        let best = landings.reduce(|best, next| match next.0.against(&best.0) {
            Ordering::Greater => next,
            _ => best,
        });
        best.map(|(_, point, runway)| (point, runway))
    }

    /// The height left over `point` once the glide has turned to it and got there, feet.
    /// Where the database has no elevation of it, the ground there tells it.
    fn left_ft(&self, point: &NavPoint) -> Option<f64> {
        let Known { glides, db, .. } = self.known;
        let start = self.start;
        let nm = start.at.distance_nm(point.at);
        let course = start.at.course_deg(point.at);
        if self.toward(course) + STEP_NM < nm {
            return None;
        }
        let arrival =
            start.altitude_after(glides, course, nm) - start.turn_costs_ft(glides, course);
        let ground = point.elevation_ft.or_else(|| db.terrain_ft(point.at))?;
        Some(arrival - ground).filter(|above| *above > 0.0)
    }

    /// The landing at the airport `point`, if the glide gets there and the aircraft can
    /// land there. What has to be looked up comes last.
    fn landing(&self, point: NavPoint) -> Option<(Merit, NavPoint, LandingRunway)> {
        let above = self.left_ft(&point)?;
        let Known {
            db,
            reports,
            limits,
            ..
        } = self.known;
        let airport = db.airport(&point.ident)?;
        if airport.point.at.distance_nm(point.at) > SAME_AIRPORT_NM {
            return None;
        }
        let report = reports.iter().find(|report| report.ident == point.ident);
        let wind = report.and_then(reported_wind).or(self.start.wind);
        let (merit, runway) = match longest(&airport) {
            Some(runway) => (Merit::of(runway, above, wind), into_wind(runway, wind)),
            None => unsurveyed(&airport, db.surface(&point.ident), above)?,
        };
        let gusts = report.and_then(|report| report.gust_kt);
        let merit = Merit {
            public: airport.usage != Usage::Private,
            seen: report.is_none_or(is_seen),
            long: limits
                .least_runway_ft
                .is_none_or(|ft| merit.length_ft >= ft),
            calm: gusts
                .zip(limits.greatest_gust_kt)
                .is_none_or(|(gusts, most)| gusts <= most),
            ..merit
        };
        Some((merit, point, runway))
    }

    /// How far the glide goes in the direction of the ring nearest to `course_deg`,
    /// nautical miles.
    fn toward(&self, course_deg: f64) -> f64 {
        let apart = |index| wrap_180(course_deg - direction(index)).abs();
        let ways = (0..DIRECTIONS).zip(&self.nm);
        let way = ways.min_by(|a, b| apart(a.0).total_cmp(&apart(b.0)));
        way.map_or(0.0, |(_, nm)| *nm)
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

/// The longest paved runway, or the longest of all where none is; none where an aeroplane
/// on wheels does not land.
fn longest(airport: &Airport) -> Option<&Runway> {
    let runways = airport.runways.iter();
    let firm = runways
        .filter(|runway| airport.site == Site::Land && runway.surface != RunwaySurface::Water);
    firm.max_by(|a, b| {
        let paved = a.surface.is_hard().cmp(&b.surface.is_hard());
        paved.then(a.length_ft.total_cmp(&b.length_ft))
    })
}

/// The landing at an airport of whose runways the database has nothing but the greatest
/// length and perhaps the `surface`.
fn unsurveyed(
    airport: &Airport,
    surface: Surface,
    above_ft: f64,
) -> Option<(Merit, LandingRunway)> {
    let on_wheels = airport.site == Site::Land && airport.runways.is_empty();
    let length_ft = airport.point.longest_runway_ft.filter(|_| on_wheels)?;
    let merit = Merit {
        surveyed: false,
        seen: true,
        public: true,
        long: true,
        calm: true,
        ample: above_ft >= AMPLE_FT,
        hard: surface == Surface::Hard,
        length_ft,
        head_wind_kt: 0.0,
    };
    let runway = LandingRunway {
        ident: None,
        ends: None,
        length_ft,
        width_ft: None,
        // That no pavement is on record does not say that there is none.
        hard: (surface == Surface::Hard).then_some(true),
    };
    Some((merit, runway))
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
        ident: Some(end.ident.clone()),
        ends: Some(
            runway
                .ends
                .each_ref()
                .map(|end| end.ident.as_str())
                .join("-"),
        ),
        length_ft: runway.length_ft,
        width_ft: Some(runway.width_ft),
        hard: Some(runway.surface.is_hard()),
    }
}

/// What speaks for an airport, what counts most first. The guide of the navigator names what
/// puts an airport before or behind the others, but no order; this one is a reading. The
/// weather stands before the owner: without an engine nothing guides the aircraft down
/// through a cloud, so a private strip that can be seen beats a public field that cannot.
#[derive(Debug, Clone, Copy)]
struct Merit {
    /// The database has its runways. A field of which only a length is known is for where
    /// there is nothing else.
    surveyed: bool,
    /// No report says that it lies in instrument weather.
    seen: bool,
    /// Not only its owner may use it.
    public: bool,
    /// The runway to land on is no shorter than the aircraft is configured to want.
    long: bool,
    /// Nor is a gust reported that is stronger.
    calm: bool,
    /// The aircraft arrives with height for a circuit.
    ample: bool,
    /// That runway is paved.
    hard: bool,
    length_ft: f64,
    /// How far it points into the wind, knots of head wind.
    head_wind_kt: f64,
}

impl Merit {
    fn of(runway: &Runway, above_ft: f64, wind: Option<Wind>) -> Self {
        let ends = runway.ends.iter().map(|end| head_wind_kt(end, wind));
        Self {
            surveyed: true,
            seen: true,
            public: true,
            long: true,
            calm: true,
            ample: above_ft >= AMPLE_FT,
            hard: runway.surface.is_hard(),
            length_ft: runway.length_ft,
            head_wind_kt: ends.fold(0.0, f64::max),
        }
    }

    fn against(&self, other: &Self) -> Ordering {
        let marks = |merit: &Self| {
            [
                merit.surveyed,
                merit.seen,
                merit.public,
                merit.long,
                merit.calm,
                merit.ample,
                merit.hard,
            ]
        };
        marks(self)
            .cmp(&marks(other))
            .then(self.length_ft.total_cmp(&other.length_ft))
            .then(self.head_wind_kt.total_cmp(&other.head_wind_kt))
    }
}
