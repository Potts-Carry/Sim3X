//! The light in the cockpit, as the photocell in a display's bezel feels it.

#[cfg(test)]
mod tests;

use sim3x_avionics::earth::LatLon;

/// Noon of the first day of 2000, from which the almanac counts, in seconds from 1970.
const ALMANAC_BEGINS_S: f64 = 946_728_000.0;
const DAY_S: f64 = 86_400.0;
/// The part of the daylight outside that falls on the instrument panel.
const REACHES_PANEL: f64 = 0.1;
/// The common logarithm of the light of a clear sky on level ground, lux, as cubics of the
/// sun's height in right angles, each from the height in degrees it begins at. From the
/// Explanatory Supplement to the Astronomical Almanac.
const CLEAR_SKY: [(f64, [f64; 4]); 6] = [
    (20.0, [3.74, 3.97, -4.07, 1.47]),
    (5.0, [3.05, 13.28, -45.98, 64.33]),
    (-0.8, [2.88, 22.26, -207.64, 1_034.30]),
    (-5.0, [2.88, 21.81, -258.11, -858.36]),
    (-12.0, [2.70, 12.17, -431.69, -1_899.83]),
    (-18.0, [13.84, 262.72, 1_447.42, 2_797.93]),
];

/// The light on the instrument panel of an aircraft at `place` under a clear sky, lux. `utc_s`
/// is the time in seconds from 1970.
#[must_use]
pub fn on_the_panel_lux(place: LatLon, utc_s: f64) -> f32 {
    (clear_sky_lux(sun_height_deg(place, utc_s)) * REACHES_PANEL) as f32
}

/// Height of the sun above the horizon at `place`, degrees, by the almanac's formula of
/// low precision.
fn sun_height_deg(place: LatLon, utc_s: f64) -> f64 {
    let days = (utc_s - ALMANAC_BEGINS_S) / DAY_S;
    let latitude = place.lat_deg.to_radians();
    let mean_longitude = 280.460 + 0.985_647_4 * days;
    let anomaly = (357.528 + 0.985_600_3 * days).to_radians();
    let longitude =
        (mean_longitude + 1.915 * anomaly.sin() + 0.020 * (2.0 * anomaly).sin()).to_radians();
    let tilt = (23.439 - 0.000_000_4 * days).to_radians();
    let right_ascension = (tilt.cos() * longitude.sin()).atan2(longitude.cos());
    let declination = (tilt.sin() * longitude.sin()).asin();
    let sidereal_h = 18.697_374_558 + 24.065_709_824_419_08 * days;
    let hour_angle = (sidereal_h * 15.0 + place.lon_deg).to_radians() - right_ascension;
    let sine =
        latitude.sin() * declination.sin() + latitude.cos() * declination.cos() * hour_angle.cos();
    sine.asin().to_degrees()
}

/// Light on level ground under a clear sky, lux; none with the sun far below the horizon.
fn clear_sky_lux(sun_deg: f64) -> f64 {
    let part = CLEAR_SKY.iter().find(|(from, _)| sun_deg >= *from);
    let Some((_, [a, b, c, d])) = part else {
        return 0.0;
    };
    let x = sun_deg / 90.0;
    10_f64.powf(a + x * (b + x * (c + x * d)))
}
