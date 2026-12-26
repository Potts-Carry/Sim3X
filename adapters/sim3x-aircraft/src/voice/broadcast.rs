//! What the airports around read out: their weather as it is there, all the time.

use sim_geo::UtcTime;
use sim3x_avionics::navdata::{Airport, PointKind};
use sim3x_avionics::sensed::{Bulletin, Terminal, Word};
use sim3x_stations::{Mast, Outlook};

use super::Outside;
use crate::data_link::observed;

/// Airports whose broadcasts are known.
const AIRPORTS: usize = 40;
/// Frequencies whose words are kept: the active and the standby one of two radios.
const KEPT: usize = 4;

/// The receivers of the communication radios.
#[derive(Debug, Clone, PartialEq, Default)]
pub(super) struct Receivers {
    outlook: Outlook,
    stations: Vec<Station>,
    /// What was read out last, the last first.
    read: Vec<Read>,
}

/// An airport with a broadcast.
#[derive(Debug, Clone, PartialEq)]
struct Station {
    khz: u32,
    mast: Mast,
    airport: Airport,
    /// A tower reads out more than the weather, and that once an hour.
    is_terminal: bool,
}

/// The words of a station.
#[derive(Debug, Clone, PartialEq)]
struct Read {
    khz: u32,
    ident: String,
    /// The minute the weather was observed at.
    observed_min: i64,
    words: Vec<Word>,
}

impl Receivers {
    /// Looks for the airports around when it is time to.
    pub(super) fn look(&mut self, outside: &Outside<'_>, now_s: f64) {
        let (at, _) = outside.place;
        if !self.outlook.is_due(at, now_s) {
            return;
        }
        self.stations.clear();
        for point in outside.db.nearest(PointKind::Airport, at, AIRPORTS) {
            let Some(airport) = outside.db.airport(&point.ident) else {
                continue;
            };
            let mast = Mast {
                at: point.at,
                elevation_ft: point.elevation_ft.unwrap_or(0.0),
            };
            let mut frequencies = airport.frequencies.iter();
            let on_the_air = frequencies.find(|sent| sent.is_automatic());
            if let Some(sent) = on_the_air {
                self.stations.push(Station {
                    khz: sent.khz,
                    is_terminal: sent.is_terminal(),
                    mast,
                    airport,
                });
            }
        }
    }

    /// What is read out on `khz`: none when no station is in reach, and no words where
    /// the weather is not known.
    pub(super) fn receive(&mut self, khz: u32, outside: &Outside<'_>) -> Option<Vec<Word>> {
        let (at, altitude_ft) = outside.place;
        let nearness = |station: &Station| station.mast.nearness(at, altitude_ft);
        let sent = self.stations.iter().filter(|station| station.khz == khz);
        let station = sent
            .filter(|station| nearness(station) > 0.0)
            .max_by(|a, b| nearness(a).total_cmp(&nearness(b)))?;
        let now = (outside.utc_s / 60.0).floor() as i64;
        let observed_min = if station.is_terminal {
            Terminal::observed(now)
        } else {
            now
        };
        let ident = &station.airport.point.ident;
        let known = self.read.iter().find(|read| {
            read.khz == khz && read.observed_min == observed_min && read.ident == **ident
        });
        if let Some(read) = known {
            return Some(read.words.clone());
        }
        let words = station.words(observed_min, outside);
        let read = Read {
            khz,
            ident: ident.to_string(),
            observed_min,
            words: words.clone(),
        };
        self.read.retain(|read| read.khz != khz);
        self.read.insert(0, read);
        self.read.truncate(KEPT);
        Some(words)
    }
}

impl Station {
    /// What it reads out of the weather at the minute `observed_min`.
    fn words(&self, observed_min: i64, outside: &Outside<'_>) -> Vec<Word> {
        let Some(field) = outside.field else {
            return Vec::new();
        };
        let point = &self.airport.point;
        let utc = UtcTime::from_unix_seconds(observed_min as f64 * 60.0);
        let Some(report) = observed(point, field, utc, outside.db) else {
            return Vec::new();
        };
        let terminal = Terminal::of(&self.airport, observed_min, report.wind_deg);
        let bulletin = Bulletin {
            report: &report,
            utc_min: observed_min.rem_euclid(1_440) as u32,
            variation_deg: outside.db.variation_deg(point.at),
            tower: self.is_terminal.then_some(terminal),
        };
        bulletin.words()
    }
}
