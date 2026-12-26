//! X-Plane's air at the airports, which its plugin tells of.

#[cfg(test)]
mod tests;

use std::net::SocketAddr;

use sim_air_link::{Air, Asker, Point};
use sim3x_avionics::earth::FEET_PER_METRE;
use sim3x_avionics::sensed::SkyCover;
use sim3x_beside::{Answer, Place};
use sim3x_stations::{CloudLayer, KNOTS_PER_M_S, Reading};
use tracing::{info, warn};

/// Height of an airport's wind mast, metres.
const MAST_M: f64 = 10.0;
/// The gusts of a layer of wind are those at the mast if it is no farther above or below, metres.
const NEAR_M: f64 = 300.0;

/// The way to the plugin.
#[derive(Debug)]
pub(crate) struct AirLink {
    asker: Asker,
    /// The number of the last question, and where it was about.
    asked: Option<(u32, Place)>,
    /// The user has been told that there are answers.
    told: bool,
}

impl AirLink {
    /// Asks the plugin at `address`, now or when X-Plane is started, about the X-Plane at
    /// `xplane`. The plugin of one on another computer cannot be asked, and one that may be here
    /// too flies in other weather.
    pub(crate) fn open(address: SocketAddr, xplane: SocketAddr) -> Option<Self> {
        if !xplane.ip().is_loopback() {
            info!("no weather by data link: X-Plane is not on this computer");
            return None;
        }
        let asker = Asker::open(address);
        let asker = asker.inspect_err(|error| {
            warn!(%error, %address, "no weather by data link: its plugin cannot be asked");
        });
        Some(Self {
            asker: asker.ok()?,
            asked: None,
            told: false,
        })
    }

    pub(crate) fn ask(&mut self, place: Place) {
        let point = Point {
            latitude_deg: place.at.lat_deg,
            longitude_deg: place.at.lon_deg,
            altitude_m: place.elevation_ft / FEET_PER_METRE + MAST_M,
        };
        self.asked = Some((self.asker.ask(&point), place));
    }

    /// The answer to the last question, if it has come.
    pub(crate) fn answer(&mut self) -> Option<Answer> {
        while let Some(answer) = self.asker.answer() {
            let Some((_, place)) = self.asked.take_if(|(number, _)| *number == answer.number)
            else {
                continue;
            };
            if !self.told {
                self.told = true;
                info!("the airports report X-Plane's weather");
            }
            let reading = answer.air.map(|air| reading(&air, place.elevation_ft));
            return Some(Answer { place, reading });
        }
        None
    }
}

/// What a weather station `elevation_ft` above the sea reads in `air`.
///
/// What falls is left out: X-Plane does not say in which unit it tells of it.
fn reading(air: &Air, elevation_ft: f64) -> Reading {
    let wind_m_s = f64::from(air.wind_m_s);
    let above_ft = |metres: f32| f64::from(metres) * FEET_PER_METRE - elevation_ft;
    let mut clouds: Vec<CloudLayer> = air
        .clouds
        .iter()
        .flatten()
        .filter(|cloud| above_ft(cloud.top_m) > 0.0)
        .filter_map(|cloud| {
            Some(CloudLayer {
                cover: cover(f64::from(cloud.cover))?,
                base_ft: above_ft(cloud.base_m).max(0.0),
            })
        })
        .collect();
    clouds.sort_by(|a, b| a.base_ft.total_cmp(&b.base_ft));
    Reading {
        wind_from_deg: f64::from(air.wind_from_deg).rem_euclid(360.0),
        wind_kt: wind_m_s * KNOTS_PER_M_S,
        gust_kt: (wind_m_s + gust_m_s(air, elevation_ft)) * KNOTS_PER_M_S,
        visibility_m: f64::from(air.visibility_m),
        sea_level_pa: f64::from(air.sea_level_pa),
        temperature_c: f64::from(air.temperature_c),
        dewpoint_c: f64::from(air.dewpoint_c.min(air.temperature_c)),
        falling: None,
        clouds,
    }
}

/// How much the gusts are over the wind in the layer of wind at the mast, if there is one,
/// metres a second.
fn gust_m_s(air: &Air, elevation_ft: f64) -> f64 {
    let mast_m = elevation_ft / FEET_PER_METRE + MAST_M;
    let away_m = |altitude_m: f32| (f64::from(altitude_m) - mast_m).abs();
    let layers = air.winds.iter().flatten();
    let near = layers.min_by(|a, b| away_m(a.altitude_m).total_cmp(&away_m(b.altitude_m)));
    near.filter(|wind| away_m(wind.altitude_m) <= NEAR_M)
        .map_or(0.0, |wind| {
            f64::from(wind.gust_m_s - wind.speed_m_s).max(0.0)
        })
}

/// The word for a part of the sky, by its eighths. None for less than half of one.
fn cover(part: f64) -> Option<SkyCover> {
    match (part * 8.0).round() {
        ..=0.0 => None,
        ..=2.0 => Some(SkyCover::Few),
        ..=4.0 => Some(SkyCover::Scattered),
        ..=7.0 => Some(SkyCover::Broken),
        _ => Some(SkyCover::Overcast),
    }
}
