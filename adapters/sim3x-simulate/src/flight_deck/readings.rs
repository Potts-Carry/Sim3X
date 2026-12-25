//! What the simulator's sensors give, in the avionics' own words.

use sim_avionics_bay::HeardTraffic;
use sim3x_aircraft::{Cockpit, Readings, StandbyReadings, servos_told};
use sim3x_avionics::earth::LatLon;
use sim3x_avionics::sensed::{Traffic, Yoke};

/// `given` with every unit at work and the aircraft in `traffic` heard, while the `yoke`'s
/// buttons are held so.
pub(super) fn of_the_simulator<'a>(
    given: &'a sim_avionics_bay::Readings<'a>,
    traffic: Vec<Traffic>,
    yoke: Yoke,
) -> Readings<'a> {
    let (air, standby) = (given.air, given.standby);
    Readings {
        utc_s: given.utc.unix_seconds(),
        solution: Some(given.solution),
        reference: true,
        fix: true,
        specific_force_m_s2: given.specific_force_m_s2,
        indicated_m_s: air.map(|air| air.indicated_m_s),
        static_pa: air.and_then(|air| air.static_pa),
        standby: Some(StandbyReadings {
            motion: standby.motion,
            specific_force_m_s2: standby.specific_force_m_s2,
            indicated_m_s: standby.air.map(|air| air.indicated_m_s),
            static_pa: standby.air.and_then(|air| air.static_pa),
        }),
        outside_air_k: air.and_then(|air| air.temperature_k),
        airframe: given.airframe,
        antenna: given.antenna,
        around: given.around,
        traffic: Some(traffic),
        ground_weather: Some(given.weather),
        servos: servos_told(given.servos, yoke),
        // The simulator has no key to talk with and no dimmer.
        cockpit: Cockpit::default(),
    }
}

/// The aircraft the receiver hears. One that sends no speed is taken to have none, as the
/// displays have no sign for an unknown one.
pub(super) fn heard(traffic: &[HeardTraffic]) -> Vec<Traffic> {
    let aircraft = |other: &HeardTraffic| Traffic {
        ident: other.ident.clone(),
        at: LatLon::new(other.latitude_deg, other.longitude_deg),
        altitude_ft: other.pressure_altitude_ft,
        geometric_ft: other.geometric_altitude_ft,
        vs_fpm: other.vertical_speed_fpm.unwrap_or(0.0),
        track_deg: other.track_deg,
        ground_speed_kt: other.ground_speed_kt.unwrap_or(0.0),
        on_ground: other.on_ground,
        vehicle: false,
        age_s: other.age_s,
    };
    traffic.iter().map(aircraft).collect()
}
