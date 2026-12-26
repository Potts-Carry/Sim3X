//! Notices about airports, and temporary flight restrictions.
//!
//! Nothing in the simulated air says that an obstruction light is out or that there is a
//! show. These are a scenario of its own, the same every time: some airports have a notice,
//! and at some small ones there is an event that nobody may fly into.

use sim3x_avionics::calendar::{Date, time_of_day};
use sim3x_avionics::earth::LatLon;
use sim3x_avionics::navdata::{Airport, NavPoint, PointKind};
use sim3x_avionics::sensed::{Advisory, AdvisoryKind, Notam};
use sim3x_stations::{chance, number};

use super::Air;

const DAY_S: f64 = 86_400.0;
/// Airports whose notices are sent.
const AIRPORTS: usize = 96;
/// The part of the airports with a notice, and the part of the small ones with an event.
const WITH_NOTICE: f64 = 0.35;
const WITH_EVENT: f64 = 0.08;
/// An airport is small up to this length of its longest runway, feet.
const SMALL_FT: f64 = 3_500.0;
/// Points of a circle.
const SIDES: u8 = 24;

/// The airports about `at` that may have something to tell of.
pub(super) fn airports(at: LatLon, air: Air<'_>) -> Vec<NavPoint> {
    air.db.nearest(PointKind::Airport, at, AIRPORTS)
}

/// The notices in force at `airports`.
pub(super) fn notices(airports: &[NavPoint], air: Air<'_>) -> Vec<Notam> {
    airports
        .iter()
        .filter_map(|point| notice(point, air))
        .collect()
}

fn notice(point: &NavPoint, air: Air<'_>) -> Option<Notam> {
    let now_s = air.utc.unix_seconds();
    let week = (now_s / DAY_S / 7.0).floor();
    let spread = |of: i64| chance(&[number(&point.ident), week as i64, of]);
    if spread(0) >= WITH_NOTICE {
        return None;
    }
    // It begins in the first four days of the week, and holds for one to three.
    let begin_s = ((week * 7.0 + spread(1) * 4.0) * 24.0).floor() * 3_600.0;
    let end_s = begin_s + (1.0 + (spread(2) * 3.0).floor()) * DAY_S;
    if !(begin_s..end_s).contains(&now_s) {
        return None;
    }
    let airport = air.db.airport(&point.ident)?;
    let place = point.ident.strip_prefix('K').unwrap_or(&point.ident);
    let what = what(&airport, spread(3));
    let number = 1.0 + (spread(4) * 60.0).floor();
    let month = Date::of(begin_s).month;
    Some(Notam {
        ident: point.ident.to_string(),
        text: format!(
            "!{place} {month:02}/{number:03.0} {place} {what} {}-{}",
            stamp(begin_s),
            stamp(end_s)
        ),
        age_min: (now_s - begin_s).rem_euclid(3_600.0) / 60.0,
    })
}

/// What a notice about `airport` says.
fn what(airport: &Airport, part: f64) -> String {
    let runway = airport.runways.first().map(|runway| {
        let [one, other] = &runway.ends;
        format!("{}/{}", one.ident, other.ident)
    });
    match (part, runway) {
        (part, Some(runway)) if part < 0.4 => format!("RWY {runway} WIP GRASS CUTTING ADJ"),
        (part, Some(runway)) if part < 0.6 => format!("RWY {runway} RWY END ID LGT U/S"),
        (part, _) if part < 0.8 => "OBST TOWER LGT 3.0NM N 420FT (260FT AGL) U/S".to_owned(),
        _ => "AIRSPACE BIRD ACT INCR SFC-2000FT".to_owned(),
    }
}

/// The restrictions at `airports` that are in force or will be within a day.
pub(super) fn restrictions(airports: &[NavPoint], air: Air<'_>) -> Vec<Advisory> {
    airports
        .iter()
        .filter_map(|point| restriction(point, air))
        .collect()
}

fn restriction(point: &NavPoint, air: Air<'_>) -> Option<Advisory> {
    let small = point.longest_runway_ft.is_some_and(|feet| feet <= SMALL_FT);
    if point.towered || !small {
        return None;
    }
    let now_s = air.utc.unix_seconds();
    let today = (now_s / DAY_S).floor();
    let event = |day: f64| {
        let spread = |of: i64| chance(&[number(&point.ident), day as i64, of]);
        if spread(0) >= WITH_EVENT {
            return None;
        }
        let begin_s = day * DAY_S + (14.0 + (spread(1) * 7.0).floor()) * 3_600.0;
        let end_s = begin_s + 4.0 * 3_600.0;
        let holds = end_s > now_s && begin_s - now_s < DAY_S;
        holds.then_some((begin_s, end_s, spread(2)))
    };
    let (begin_s, end_s, part) = event(today).or_else(|| event(today + 1.0))?;
    let field_ft = point.elevation_ft.unwrap_or(0.0);
    let (what, above_ft, nm) = if part < 0.5 {
        ("AIR SHOW", 5_000.0, 5.0)
    } else {
        ("SPORTING EVENT", 3_000.0, 3.0)
    };
    let ceiling = ((field_ft + above_ft) / 100.0).ceil() * 100.0;
    let active = begin_s <= now_s;
    let when = if active {
        format!("IN EFFECT UNTIL {}", stamp(end_s))
    } else {
        format!("IN EFFECT {}-{}", stamp(begin_s), stamp(end_s))
    };
    let turn = 360.0 / f64::from(SIDES);
    Some(Advisory {
        kind: AdvisoryKind::FlightRestriction { active },
        text: format!(
            "TFR {}/{:04.0} {}: {what} WITHIN {nm:.0}NM SFC-{ceiling:.0}FT MSL. {when}",
            Date::of(begin_s).year.rem_euclid(10),
            1_000.0 + (part * 9_000.0).floor(),
            point.ident,
        ),
        outline: (0..SIDES)
            .map(|side| point.at.moved(f64::from(side) * turn, nm))
            .collect(),
        height_ft: None,
        age_min: 0.0,
    })
}

/// A moment as notices write it: the year, the month, the day, the hour and the minute.
fn stamp(utc_s: f64) -> String {
    let Date { year, month, day } = Date::of(utc_s);
    let [hour, minute, _] = time_of_day(utc_s);
    let year = year.rem_euclid(100);
    format!("{year:02}{month:02}{day:02}{hour:02}{minute:02}")
}
