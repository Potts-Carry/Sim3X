//! What the simulator's sensors give, in the avionics' own words.

use glam::{DQuat, DVec3};
use sim_avionics_bay::{HeardTraffic, SatelliteFix};
use sim_core::VehicleState;
use sim_geo::{LocalFrame, geodetic_to_ecef};
use sim_indicate::magnetic_variation_rad;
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
    let fix = given.receivers.first().and_then(|receiver| receiver.fix);
    Readings {
        utc_s: given.utc.unix_seconds(),
        solution: Some(solution(given, fix)),
        reference: true,
        fix: fix.is_some(),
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

/// The navigation solution of the attitude reference and of the `fix` of the satellite receiver.
///
/// The reference finds magnetic north, and a solution goes by true north. Without a fix the
/// attitude is all there is to it: the place is that of the antennas, only so that the
/// variation there can be known, and the aircraft has no speed.
fn solution(given: &sim_avionics_bay::Readings<'_>, fix: Option<SatelliteFix>) -> VehicleState {
    let place = fix.map_or(given.antenna.position, |fix| fix.position);
    let velocity_ned = fix.map_or(DVec3::ZERO, |fix| fix.velocity_ned_m_s);
    let from_level = LocalFrame::at(&place).ned_to_ecef();
    let east_rad = magnetic_variation_rad(place).unwrap_or(0.0);
    let to_true_north = DQuat::from_rotation_z(east_rad);
    VehicleState {
        position_ecef: geodetic_to_ecef(&place),
        velocity_ecef: from_level * velocity_ned,
        attitude: (DQuat::from_mat3(&from_level) * to_true_north * given.attitude).normalize(),
        angular_rate_body: given.rates_body_rad_s,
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
