//! The standby instrument: gyroscopes, a magnetometer and pressure sensors of its own,
//! apart from the primary units and each a little off in its own way.

use glam::DVec3;
use sim_core::VehicleState;
use sim3x_avionics::earth::wrap_360;
use sim3x_avionics::navdata::NavDb;
use sim3x_avionics::sensed::Standby;
use sim3x_avionics::suite::selections::STANDARD_INHG;

use crate::air_data::{AirDataComputer, Pressures};
use crate::installation::Motion;

/// How far the instrument's level lies from the aircraft's, degrees of pitch and bank.
const LEVEL_OFF_DEG: [f64; 2] = [0.3, -0.4];
/// Deviation of its magnetometer, degrees.
const HEADING_OFF_DEG: f64 = 1.5;
/// Error of its airspeed, knots.
const AIRSPEED_OFF_KT: f64 = -1.0;
/// Error of its altitude, feet.
const ALTITUDE_OFF_FT: f64 = 15.0;

/// What there is for the standby instrument to measure.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StandbyReadings {
    /// How the aircraft it is bolted to moves.
    pub motion: VehicleState,
    /// Specific force at its accelerometers, body axes, metres per second squared.
    pub specific_force_m_s2: Option<DVec3>,
    /// Indicated airspeed, metres per second.
    pub indicated_m_s: Option<f64>,
    /// Pressure at the static port, pascals.
    pub static_pa: Option<f64>,
}

/// The instrument's memory.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct StandbyInstrument {
    air: AirDataComputer,
    /// The setting of its altimeter, inches of mercury.
    baro_inhg: f64,
}

impl Default for StandbyInstrument {
    fn default() -> Self {
        Self {
            air: AirDataComputer::default(),
            baro_inhg: STANDARD_INHG,
        }
    }
}

impl StandbyInstrument {
    /// Sets its altimeter to `inhg` inches of mercury, as its own knob and the flight
    /// display do.
    pub(crate) fn set_baro(&mut self, inhg: f64) {
        self.baro_inhg = inhg;
    }

    /// What it shows after `dt_s` with `readings`. While it is not `aligned` it has no
    /// attitude.
    pub(crate) fn step(
        &mut self,
        readings: StandbyReadings,
        aligned: bool,
        db: &dyn NavDb,
        dt_s: f64,
    ) -> Standby {
        let motion = Motion::of(&readings.motion, readings.specific_force_m_s2);
        let pressures = readings.static_pa.map(|static_pa| Pressures {
            indicated_m_s: readings.indicated_m_s.unwrap_or(0.0),
            static_pa,
            // It has neither a temperature probe nor one for the angle of attack.
            temperature_k: None,
            upward_m_s2: motion.upward_m_s2(),
            normal_g: None,
        });
        let mut air = self.air.step(pressures, 0.0, dt_s);
        if let Some(air) = &mut air {
            air.ias_kt = (air.ias_kt + AIRSPEED_OFF_KT).max(0.0);
            air.pressure_alt_ft += ALTITUDE_OFF_FT;
        }
        let attitude = aligned.then(|| {
            let mut attitude = motion.attitude(db);
            let [pitch, roll] = LEVEL_OFF_DEG;
            attitude.pitch_deg += pitch;
            attitude.roll_deg += roll;
            attitude.heading_deg = attitude
                .heading_deg
                .map(|heading| wrap_360(heading + HEADING_OFF_DEG));
            attitude
        });
        Standby {
            air,
            attitude,
            baro_inhg: Some(self.baro_inhg),
        }
    }
}
