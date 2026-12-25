//! Datagrams as X-Plane sends and takes them, and an aircraft flown through them.

mod flown;
mod reading;
mod setting;

use std::collections::BTreeMap;

use crate::datarefs::Receiver;
use crate::{Record, requests};

/// The evening of 24 December 2026, seconds from 1970.
const TODAY_S: f64 = 1_798_160_400.0;

/// X-Plane's datarefs. It reads those that it does not have as zero.
#[derive(Debug, Clone, Default)]
struct Datarefs(BTreeMap<String, f32>);

impl Datarefs {
    /// A Cessna on its way north-east over Delaware, as X-Plane 12.4.4 told of it.
    fn flying() -> Self {
        let mut datarefs = Self::default();
        for (path, value) in [
            ("sim/time/total_flight_time_sec", 81.25),
            ("sim/time/zulu_date_days", 357.0),
            ("sim/time/zulu_time_sec", 61_200.0),
            ("sim/cockpit2/gauges/indicators/pitch_AHARS_deg_pilot", 2.5),
            ("sim/cockpit2/gauges/indicators/roll_AHARS_deg_pilot", -10.0),
            (
                "sim/cockpit2/gauges/indicators/heading_AHARS_deg_mag_pilot",
                57.0,
            ),
            ("sim/flightmodel/forces/g_side", 0.098),
            ("sim/flightmodel/forces/g_nrml", 1.03),
            ("sim/cockpit2/gauges/indicators/airspeed_kts_pilot", 104.0),
            ("sim/cockpit2/gauges/indicators/altitude_ft_stby", 3_450.0),
            (
                "sim/cockpit2/gauges/actuators/barometer_setting_in_hg_stby",
                29.921_26,
            ),
            ("sim/cockpit2/temperature/outside_air_temp_degc", 8.5),
            ("sim/flightmodel/position/latitude", 39.129_5),
            ("sim/flightmodel/position/longitude", -75.466),
            ("sim/flightmodel/position/elevation", 1_000.0),
            ("sim/flightmodel/position/groundspeed", 50.0),
            ("sim/flightmodel/position/hpath", -319.0),
            ("sim/flightmodel/position/local_vy", 1.524),
            (
                "sim/cockpit2/engine/indicators/engine_speed_rpm[0]",
                2_310.0,
            ),
            (
                "sim/cockpit2/engine/indicators/oil_temperature_deg_C[0]",
                153.9,
            ),
            (
                "sim/cockpit2/engine/indicators/CHT_CYL_deg_cel[1]",
                88.055_56,
            ),
            (
                "sim/cockpit2/engine/indicators/fuel_flow_kg_sec[0]",
                0.007_559_9,
            ),
            ("sim/cockpit2/fuel/fuel_quantity[1]", 39.4),
            ("sim/cockpit2/controls/flap_system_deploy_ratio", 0.333_333),
            ("sim/cockpit2/controls/elevator_trim", 0.07),
            ("sim/cockpit2/tcas/indicators/tcas_num_acf", 1.0),
        ] {
            datarefs.set(path, value);
        }
        datarefs
    }

    fn set(&mut self, path: &str, value: f32) {
        self.0.insert(path.to_owned(), value);
    }

    fn get(&self, path: &str) -> f32 {
        self.0.get(path).copied().unwrap_or_default()
    }

    fn receiver(&mut self, index: usize, parts: &[(Receiver, f32)], ident: &str) {
        for (part, value) in parts {
            self.set(&part.of(index), *value);
        }
        for (letter, code) in ident.bytes().chain([0; 4]).take(4).enumerate() {
            self.set(&Receiver::Letter(letter).of(index), f32::from(code));
        }
    }

    /// The datagram that X-Plane sends when it has taken all the requests.
    fn datagram(&self) -> Vec<u8> {
        let mut datagram = b"RREF,".to_vec();
        for request in requests() {
            assert!(request.starts_with(b"RREF\0") && request.len() == 413);
            datagram.extend(&request[9..13]);
            datagram.extend(self.get(&text(&request[13..])).to_le_bytes());
        }
        datagram
    }

    fn record(&self) -> Record {
        Record::read(&self.datagram(), TODAY_S).unwrap()
    }

    /// Takes a dataref as X-Plane does.
    fn take(&mut self, datagram: &[u8]) {
        assert!(datagram.starts_with(b"DREF\0") && datagram.len() == 509);
        let value = f32::from_le_bytes(datagram[5..9].try_into().unwrap());
        self.set(&text(&datagram[9..]), value);
    }
}

/// The text up to the first zero.
fn text(bytes: &[u8]) -> String {
    let end = bytes.iter().position(|byte| *byte == 0).unwrap();
    String::from_utf8(bytes[..end].to_vec()).unwrap()
}
