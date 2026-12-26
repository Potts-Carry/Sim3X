//! What the airports' weather stations read in the simulated air.

use sim_atmosphere::{AtmosphereSample, PrecipitationKind};
use sim_geo::{Geodetic, UtcTime, egm96_undulation_m};
use sim3x_avionics::earth::FEET_PER_METRE;
use sim3x_avionics::navdata::NavPoint;
use sim3x_avionics::sensed::{Forecast, Metar, SkyCover};
use sim3x_stations::{CloudLayer, KNOTS_PER_M_S, Precipitation, Reading};

use super::Air;
use super::scan::CLOUD_KG_M3;

pub(super) const FREEZING_K: f64 = 273.15;
const CLOUD_STEP_FT: f64 = 500.0;
const CLOUD_TOP_FT: f64 = 12_000.0;
/// Height of the wind mast and the sensors, metres.
pub(super) const MAST_M: f64 = 10.0;
/// Less than this is not told, millimetres an hour, and what is no longer light rain and no
/// longer moderate rain.
const RAIN_MM_H: [f64; 3] = [0.1, 2.5, 7.6];

/// The reports partly received.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Reports {
    pub(super) of: Vec<Metar>,
    stations: Vec<NavPoint>,
}

impl Reports {
    pub(super) const fn of(stations: Vec<NavPoint>) -> Self {
        Self {
            of: Vec::new(),
            stations,
        }
    }

    /// Receives one piece, and says whether it was the last.
    pub(super) fn receive(&mut self, air: Air<'_>) -> bool {
        if let Some(station) = self.stations.pop() {
            let read = observe(&station, air);
            let report = read.map(|read| read.report(&station, air.utc.unix_seconds()));
            self.of.extend(report);
        }
        self.stations.is_empty()
    }
}

/// The forecasts partly received.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Forecasts {
    pub(super) of: Vec<Forecast>,
    stations: Vec<NavPoint>,
}

impl Forecasts {
    pub(super) const fn of(stations: Vec<NavPoint>) -> Self {
        Self {
            of: Vec::new(),
            stations,
        }
    }

    /// Receives one piece, and says whether it was the last.
    pub(super) fn receive(&mut self, air: Air<'_>) -> bool {
        if let Some(station) = self.stations.pop() {
            let read = observe(&station, air);
            let forecast = read.map(|read| read.forecast(&station, air.utc.unix_seconds()));
            self.of.extend(forecast);
        }
        self.stations.is_empty()
    }
}

/// What the instruments of `station` read, unless its elevation is not known or the air there
/// is.
pub(super) fn observe(station: &NavPoint, air: Air<'_>) -> Option<Reading> {
    let field_ft = station.elevation_ft?;
    let at = Geodetic::from_degrees(station.at.lat_deg, station.at.lon_deg, 0.0);
    let geoid_m = egm96_undulation_m(at.lat_rad, at.lon_rad);
    let sample = |above_ft: f64| {
        let height_m = geoid_m + MAST_M + (field_ft + above_ft) / FEET_PER_METRE;
        air.field.sample(&Geodetic { height_m, ..at }, air.utc).ok()
    };
    let ground = sample(0.0)?;
    let steps = (CLOUD_TOP_FT / CLOUD_STEP_FT) as u32;
    let ceiling_ft = (1..=steps)
        .map(|step| f64::from(step) * CLOUD_STEP_FT)
        .find(|above_ft| {
            sample(*above_ft).is_some_and(|s| s.weather.liquid_water_content_kg_m3 > CLOUD_KG_M3)
        });
    let (wind_from_deg, wind_kt) = wind_of(&ground);
    let weather = &ground.weather;
    Some(Reading {
        wind_from_deg,
        wind_kt,
        gust_kt: wind_kt + weather.gust_ned_m_s.length() * KNOTS_PER_M_S,
        visibility_m: weather.visibility_m,
        sea_level_pa: weather.sea_level_pressure_pa,
        temperature_c: ground.temperature_k - FREEZING_K,
        dewpoint_c: weather.dewpoint_k - FREEZING_K,
        falling: falling(&ground),
        clouds: ceiling_ft
            .map(|base_ft| CloudLayer {
                cover: SkyCover::Overcast,
                base_ft,
            })
            .into_iter()
            .collect(),
    })
}

/// Where the wind comes from, true degrees, and its speed, knots.
pub(super) fn wind_of(sample: &AtmosphereSample) -> (f64, f64) {
    let wind = sample.wind_ned_m_s;
    let from_deg = (-wind.y).atan2(-wind.x).to_degrees().rem_euclid(360.0);
    (from_deg, wind.x.hypot(wind.y) * KNOTS_PER_M_S)
}

/// Minutes since 1970, and the day of the month, the hour and the minute they are.
pub(super) fn clock(utc: UtcTime) -> (i64, [i64; 3]) {
    sim3x_stations::clock(utc.unix_seconds())
}

fn falling(ground: &AtmosphereSample) -> Option<Precipitation> {
    let rate = ground.weather.precip_rate_mm_h;
    let [least, moderate, heavy] = RAIN_MM_H;
    match ground.weather.precip_kind {
        _ if rate < least => None,
        PrecipitationKind::None => None,
        PrecipitationKind::Snow => Some(Precipitation::Snow),
        _ if rate < moderate => Some(Precipitation::LightRain),
        _ if rate < heavy => Some(Precipitation::Rain),
        _ => Some(Precipitation::HeavyRain),
    }
}
