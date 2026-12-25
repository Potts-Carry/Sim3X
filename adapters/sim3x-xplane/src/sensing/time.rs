//! The time of day and the date.

use crate::datarefs::{DAY, TIME};
use crate::record::Record;

const DAY_S: f64 = 86_400.0;

/// Seconds from 1970 of the moment `record` tells of. X-Plane knows the day of the year alone:
/// it is that day in the year which brings it nearest to today.
pub(crate) fn utc_s(record: &Record) -> Option<f64> {
    let into_year_s = record.number(DAY)?.floor() * DAY_S + record.number(TIME)?;
    let today_s = record.today_s();
    let year = 1970 + (today_s / DAY_S / 365.2425) as i64;
    let years = [year - 1, year, year + 1];
    let moments = years.map(|year| days_before(year) as f64 * DAY_S + into_year_s);
    let away = |moment: &f64| (moment - today_s).abs();
    moments
        .into_iter()
        .min_by(|a, b| away(a).total_cmp(&away(b)))
}

/// Days from the beginning of 1970 to that of `year`.
const fn days_before(year: i64) -> i64 {
    let past = year - 1;
    let leap = past / 4 - past / 100 + past / 400;
    // As many leap days came before 1970.
    (year - 1970) * 365 + leap - 477
}
