//! Pilots' reports.
//!
//! Who flies near an airport, how high and when is a scenario of its own, the same every
//! time. What these pilots report is what the simulated air is like there.

use sim_atmosphere::AtmosphereSample;
use sim_geo::{Geodetic, UtcTime, egm96_undulation_m};
use sim3x_avionics::earth::{FEET_PER_METRE, LatLon};
use sim3x_avionics::navdata::NavPoint;
use sim3x_avionics::sensed::{Intensity, PilotReport, Reported, SkyCover};
use sim3x_stations::{chance, number};

use super::Air;
use super::report::{FREEZING_K, clock, wind_of};
use super::survey::{icing, is_cloudy, turbulence};

/// The part of the airports a pilot reports from.
const REPORTING: f64 = 0.4;
/// The oldest report that is sent, minutes.
const OLDEST_MIN: f64 = 60.0;
/// The farthest a pilot reports from an airport, nautical miles.
const FARTHEST_NM: f64 = 15.0;
const LOWEST_FT: f64 = 2_500.0;
const HIGHEST_FT: f64 = 9_500.0;
/// The sky is judged in so many directions, this far away.
const EIGHTHS: u8 = 8;
const AROUND_NM: f64 = 4.0;
/// How far the clouds are looked for, up and down, feet.
const HEIGHTS_FT: [f64; 6] = [-4_000.0, -2_500.0, -1_000.0, 1_000.0, 2_500.0, 5_000.0];

/// The reports partly received.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Pilots {
    pub(super) of: Vec<PilotReport>,
    airports: Vec<NavPoint>,
}

impl Pilots {
    pub(super) const fn near(airports: Vec<NavPoint>) -> Self {
        Self {
            of: Vec::new(),
            airports,
        }
    }

    /// Receives one piece, and says whether it was the last.
    pub(super) fn receive(&mut self, air: Air<'_>) -> bool {
        if let Some(airport) = self.airports.pop() {
            self.of.extend(report(&airport, air));
        }
        self.airports.is_empty()
    }
}

/// The report of the pilot who flies near `airport` in this hour, if there is one and the
/// flight has been made.
fn report(airport: &NavPoint, air: Air<'_>) -> Option<PilotReport> {
    let now_s = air.utc.unix_seconds();
    let hour = (now_s / 3_600.0).floor();
    let spread = |of: i64| chance(&[number(&airport.ident), hour as i64, of]);
    if spread(0) >= REPORTING {
        return None;
    }
    let made_s = (hour + spread(1)) * 3_600.0;
    let age_min = (now_s - made_s) / 60.0;
    if !(0.0..OLDEST_MIN).contains(&age_min) {
        return None;
    }
    let radial = (spread(2) * 36.0).floor() * 10.0;
    let nm = (spread(3) * FARTHEST_NM).round();
    let at = airport.at.moved(radial, nm);
    let field_ft = airport.elevation_ft.unwrap_or(0.0);
    let altitude_ft = LOWEST_FT + spread(4) * (HIGHEST_FT - LOWEST_FT);
    let altitude_ft = field_ft + (altitude_ft / 500.0).round() * 500.0;
    let then = Air {
        utc: UtcTime::from_unix_seconds(made_s),
        ..air
    };
    let met = sample(at, altitude_ft, then)?;
    let sky = sky(at, altitude_ft, &met, then);
    let ice = icing(met.weather.icing_severity);
    let bumps = turbulence(met.weather.turbulence_edr);
    let of = if ice > Intensity::Negligible && ice >= bumps {
        Reported::Icing(ice)
    } else if bumps > Intensity::Negligible {
        Reported::Turbulence(bumps)
    } else {
        Reported::Sky(sky)
    };
    let place = format!("{}{radial:03.0}{nm:03.0}", airport.ident);
    Some(PilotReport {
        at,
        of,
        text: text(&place, altitude_ft, [ice, bumps], sky, &met, then.utc),
        age_min,
    })
}

fn sample(at: LatLon, altitude_ft: f64, air: Air<'_>) -> Option<AtmosphereSample> {
    let place = Geodetic::from_degrees(at.lat_deg, at.lon_deg, 0.0);
    let height_m = egm96_undulation_m(place.lat_rad, place.lon_rad) + altitude_ft / FEET_PER_METRE;
    air.field
        .sample(&Geodetic { height_m, ..place }, air.utc)
        .ok()
}

/// How much of the sky a pilot at `at` sees covered, above and below.
fn sky(at: LatLon, altitude_ft: f64, met: &AtmosphereSample, air: Air<'_>) -> SkyCover {
    if is_cloudy(met) {
        return SkyCover::InCloud;
    }
    let covered = |eighth: &u8| {
        let there = at.moved(360.0 / f64::from(EIGHTHS) * f64::from(*eighth), AROUND_NM);
        HEIGHTS_FT.iter().any(|height| {
            sample(there, altitude_ft + height, air).is_some_and(|sample| is_cloudy(&sample))
        })
    };
    match (0..EIGHTHS).filter(covered).count() {
        0 => SkyCover::Clear,
        1 | 2 => SkyCover::Few,
        3 | 4 => SkyCover::Scattered,
        5..=7 => SkyCover::Broken,
        _ => SkyCover::Overcast,
    }
}

/// The report in the code it is sent in.
fn text(
    place: &str,
    altitude_ft: f64,
    [ice, bumps]: [Intensity; 2],
    sky: SkyCover,
    met: &AtmosphereSample,
    utc: UtcTime,
) -> String {
    let urgent = ice.max(bumps) >= Intensity::Severe;
    let (_, [_, hour, minute]) = clock(utc);
    let (from, kt) = wind_of(met);
    let cover = match sky {
        SkyCover::Unknown => "UNKN",
        SkyCover::Clear => "SKC",
        SkyCover::Few => "FEW",
        SkyCover::Scattered => "SCT",
        SkyCover::Broken => "BKN",
        SkyCover::Overcast => "OVC",
        SkyCover::InCloud => "IMC",
    };
    let celsius = met.temperature_k - FREEZING_K;
    let sign = if celsius.round() < 0.0 { "M" } else { "" };
    let severity = |intensity| match intensity {
        Intensity::Negligible => "NEG",
        Intensity::Trace | Intensity::TraceToLight => "TRACE",
        Intensity::Light | Intensity::LightToModerate => "LGT",
        Intensity::Moderate | Intensity::ModerateToSevere => "MOD",
        Intensity::Severe => "SEV",
        Intensity::Extreme => "EXTRM",
    };
    format!(
        "{} /OV {place}/TM {hour:02}{minute:02}/FL{:03.0}/TP C172/SK {cover}/TA {sign}{:02.0}\
         /WV {from:03.0}{kt:02.0}KT/TB {}/IC {}",
        if urgent { "UUA" } else { "UA" },
        altitude_ft / 100.0,
        celsius.abs(),
        severity(bumps),
        severity(ice),
    )
}
