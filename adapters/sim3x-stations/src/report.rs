//! The airports' weather reports and forecasts, in the code they are sent in.

#[cfg(test)]
mod tests;

use sim3x_avionics::earth::LatLon;
use sim3x_avionics::navdata::{NavDb, NavPoint, PointKind};
use sim3x_avionics::sensed::{Forecast, Metar, SkyCover};

/// Airports that are heard.
pub const MOST_STATIONS: usize = 24;
/// An airport with a runway this long reports its weather, as one with a tower does.
const REPORTING_RUNWAY_FT: f64 = 4_800.0;

/// Knots in a metre a second.
pub const KNOTS_PER_M_S: f64 = 3_600.0 / 1_852.0;
/// Metres in a statute mile.
pub const METRES_PER_MILE: f64 = 1_609.344;
/// Reports give no better visibility than this, statute miles.
pub const FARTHEST_SM: f64 = 10.0;
const PASCALS_PER_INHG: f64 = 3_386.389;
/// A wind below this has no direction in a report, knots.
const CALM_KT: f64 = 3.0;
/// A gust is told when it is this much over the wind, knots.
const GUST_KT: f64 = 5.0;

/// The airports about `at` that report their weather.
#[must_use]
pub fn reporting(at: LatLon, db: &dyn NavDb) -> Vec<NavPoint> {
    let long = |feet: f64| feet >= REPORTING_RUNWAY_FT;
    db.nearest(PointKind::Airport, at, MOST_STATIONS * 4)
        .into_iter()
        .filter(|field| field.towered || field.longest_runway_ft.is_some_and(long))
        .take(MOST_STATIONS)
        .collect()
}

/// What falls from the sky.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Precipitation {
    /// Snow.
    Snow,
    /// Light rain.
    LightRain,
    /// Moderate rain.
    Rain,
    /// Heavy rain.
    HeavyRain,
}

/// Clouds at one height.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CloudLayer {
    /// How much of the sky they cover.
    pub cover: SkyCover,
    /// Where they begin, feet above the airport.
    pub base_ft: f64,
}

/// What the instruments of an airport's weather station read.
#[derive(Debug, Clone, PartialEq)]
pub struct Reading {
    /// Where the wind comes from, true degrees.
    pub wind_from_deg: f64,
    /// Its speed, knots.
    pub wind_kt: f64,
    /// Its speed in the gusts, knots.
    pub gust_kt: f64,
    /// Visibility, metres.
    pub visibility_m: f64,
    /// Pressure at sea level, pascals.
    pub sea_level_pa: f64,
    /// Temperature, Celsius.
    pub temperature_c: f64,
    /// Dew point, Celsius.
    pub dewpoint_c: f64,
    /// What falls. None when nothing does, and when it is not known, of which the report says
    /// the same: nothing.
    pub falling: Option<Precipitation>,
    /// The clouds, the lowest first.
    pub clouds: Vec<CloudLayer>,
}

impl Reading {
    /// The report of the airport `station` that reads this at `utc_s`, seconds from 1970.
    #[must_use]
    pub fn report(&self, station: &NavPoint, utc_s: f64) -> Metar {
        let is_ceiling =
            |layer: &&CloudLayer| matches!(layer.cover, SkyCover::Broken | SkyCover::Overcast);
        let blows = self.wind_kt >= CALM_KT;
        let gusts = self.gust_kt > self.wind_kt + GUST_KT;
        let mut metar = Metar {
            ident: station.ident.to_string(),
            at: station.at,
            text: String::new(),
            ceiling_ft: self.clouds.iter().find(is_ceiling).map(|l| l.base_ft),
            visibility_sm: Some(self.visibility_sm()),
            wind_deg: blows.then_some(self.wind_from_deg),
            wind_kt: self.wind_kt,
            gust_kt: gusts.then_some(self.gust_kt),
            altimeter_inhg: Some(self.sea_level_pa / PASCALS_PER_INHG),
            temperature_c: Some(self.temperature_c),
            dewpoint_c: Some(self.dewpoint_c),
            age_min: 0.0,
        };
        let (_, [day, hour, minute]) = clock(utc_s);
        metar.text = format!(
            "METAR {} {day:02}{hour:02}{minute:02}Z AUTO {} {}{} {} {}/{} A{:04.0}",
            metar.ident,
            wind(&metar),
            miles(self.visibility_sm()),
            self.weather(),
            self.sky("CLR"),
            degrees(self.temperature_c),
            degrees(self.dewpoint_c),
            self.sea_level_pa / PASCALS_PER_INHG * 100.0,
        );
        metar
    }

    /// The forecast for a day on which the weather at `station` stays as it is.
    #[must_use]
    pub fn forecast(&self, station: &NavPoint, utc_s: f64) -> Forecast {
        let metar = self.report(station, utc_s);
        let (minutes, [day, hour, minute]) = clock(utc_s);
        let tomorrow = day_of_month(minutes.div_euclid(1_440) + 1);
        let visibility = if self.visibility_sm() > 6.0 {
            "P6SM".to_owned()
        } else {
            miles(self.visibility_sm())
        };
        let text = format!(
            "TAF {} {day:02}{hour:02}{minute:02}Z {day:02}{hour:02}/{tomorrow:02}{hour:02} {} {visibility}{} {}",
            metar.ident,
            wind(&metar),
            self.weather(),
            self.sky("SKC"),
        );
        Forecast {
            ident: metar.ident,
            text,
            age_min: 0.0,
        }
    }

    fn visibility_sm(&self) -> f64 {
        (self.visibility_m / METRES_PER_MILE).min(FARTHEST_SM)
    }

    const fn weather(&self) -> &'static str {
        match self.falling {
            None => "",
            Some(Precipitation::Snow) => " SN",
            Some(Precipitation::LightRain) => " -RA",
            Some(Precipitation::Rain) => " RA",
            Some(Precipitation::HeavyRain) => " +RA",
        }
    }

    /// The clouds, or the word for a `clear` sky.
    fn sky(&self, clear: &str) -> String {
        let told = self.clouds.iter().filter_map(|layer| {
            let cover = match layer.cover {
                SkyCover::Few => "FEW",
                SkyCover::Scattered => "SCT",
                SkyCover::Broken => "BKN",
                SkyCover::Overcast => "OVC",
                SkyCover::Unknown | SkyCover::Clear | SkyCover::InCloud => return None,
            };
            Some(format!("{cover}{:03.0}", layer.base_ft / 100.0))
        });
        let told: Vec<String> = told.collect();
        if told.is_empty() {
            clear.to_owned()
        } else {
            told.join(" ")
        }
    }
}

/// Minutes since 1970 at `utc_s`, seconds since then, and the day of the month, the hour and the
/// minute they are.
#[must_use]
pub fn clock(utc_s: f64) -> (i64, [i64; 3]) {
    let minutes = (utc_s / 60.0).floor() as i64;
    let parts = [
        day_of_month(minutes.div_euclid(1_440)),
        minutes.div_euclid(60).rem_euclid(24),
        minutes.rem_euclid(60),
    ];
    (minutes, parts)
}

/// The day of the month `days` after the first of January 1970, by the civil calendar.
#[must_use]
pub const fn day_of_month(days: i64) -> i64 {
    // Counted from the first of March of the year 0, a leap day ends its year.
    let of_era = (days + 719_468).rem_euclid(146_097);
    let year = (of_era - of_era / 1_460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year + year / 4 - year / 100);
    let month = (5 * of_year + 2) / 153;
    of_year - (153 * month + 2) / 5 + 1
}

fn degrees(celsius: f64) -> String {
    let sign = if celsius.round() < 0.0 { "M" } else { "" };
    format!("{sign}{:02.0}", celsius.abs())
}

fn wind(metar: &Metar) -> String {
    let Some(from) = metar.wind_deg else {
        return "00000KT".to_owned();
    };
    let tens = (from / 10.0).round().rem_euclid(36.0) * 10.0;
    let from = if tens == 0.0 { 360.0 } else { tens };
    let gust = metar.gust_kt.map(|kt| format!("G{kt:02.0}"));
    format!(
        "{from:03.0}{:02.0}{}KT",
        metar.wind_kt,
        gust.unwrap_or_default()
    )
}

fn miles(visibility: f64) -> String {
    match (visibility * 4.0).round() {
        ..=1.0 => "1/4SM".to_owned(),
        2.0 => "1/2SM".to_owned(),
        3.0 => "3/4SM".to_owned(),
        _ => format!("{visibility:.0}SM"),
    }
}
