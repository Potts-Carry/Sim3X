//! The navigation receivers.

use sim3x_avionics::earth::{wrap_180, wrap_360};
use sim3x_avionics::sensed::{NavGuidance, NavSignal};

use crate::datarefs::{LETTERS, Receiver as Part};
use crate::record::Record;

/// The kinds of station that X-Plane adds up.
const RANGE: u32 = 4;
const LOCALIZER: u32 = 8 | 16;
const SLOPE: u32 = 32;
/// X-Plane's glide slope needle, degrees for each dot down.
const SLOPE_DEG_PER_DOT: f64 = 0.28;
/// Its needles travel this long to another station, seconds.
const TRAVEL_S: f64 = 2.0;
/// It goes on telling of the station before for some seconds. If the same letters are still
/// there after this long, the station on the new frequency has them, too.
const SAME_STATION_S: f64 = 10.0;

/// What is remembered of a receiver between two frames.
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Receiver {
    khz: Option<u32>,
    ident: String,
    /// While a station is awaited after tuning: for how long, seconds, and which was before.
    tuned: Option<(f64, String)>,
}

impl Receiver {
    /// What receiver `index` hears in `record`, `dt_s` after the one before.
    pub(crate) fn receive(
        &mut self,
        record: &Record,
        index: usize,
        dt_s: f64,
    ) -> Option<NavSignal> {
        let number = |part: Part| record.number(&part.of(index));
        let khz = (number(Part::Frequency)? * 10.0).round() as u32;
        let ident = ident(record, index);
        if self.khz.is_some_and(|before| before != khz) {
            self.tuned = Some((0.0, std::mem::take(&mut self.ident)));
        } else if let Some((since_s, _)) = &mut self.tuned {
            *since_s += dt_s;
        }
        self.khz = Some(khz);
        self.ident.clone_from(&ident);
        if let Some((since_s, before)) = &self.tuned {
            let stale = !before.is_empty() && *before == ident && *since_s < SAME_STATION_S;
            if stale || *since_s < TRAVEL_S {
                return None;
            }
        }
        self.tuned = None;
        Some(NavSignal {
            khz,
            ident,
            guidance: guidance(record, index)?,
            dme_nm: number(Part::Distance).filter(|_| record.flag(&Part::HasDistance.of(index))),
        })
    }
}

fn guidance(record: &Record, index: usize) -> Option<NavGuidance> {
    let number = |part: Part| record.number(&part.of(index));
    let kind = number(Part::Kind)? as u32;
    let bearing_deg = number(Part::Bearing)?;
    if kind & RANGE != 0 {
        return Some(NavGuidance::Vor {
            radial_deg: wrap_360(bearing_deg + 180.0),
        });
    }
    if kind & LOCALIZER == 0 {
        return None;
    }
    let course_deg = number(Part::Course)?;
    let right_deg = wrap_180(bearing_deg - course_deg);
    // Behind the station there is a beam too, but none of the avionics' is flown by it.
    if right_deg.abs() > 90.0 {
        return None;
    }
    let hears_slope = kind & SLOPE != 0 && !record.flag(&Part::SlopeFlag.of(index));
    Some(NavGuidance::Localizer {
        course_deg: wrap_360(course_deg),
        right_deg,
        // Needle up is negative there.
        up_deg: number(Part::SlopeDots)
            .filter(|_| hears_slope)
            .map(|down| -down * SLOPE_DEG_PER_DOT),
    })
}

fn ident(record: &Record, index: usize) -> String {
    (0..LETTERS)
        .filter_map(|letter| record.number(&Part::Letter(letter).of(index)))
        .map(|code| char::from(code as u8))
        .take_while(char::is_ascii_graphic)
        .collect()
}
