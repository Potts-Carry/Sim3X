//! The datarefs that are read. Their names, units and signs are those of X-Plane's
//! `DataRefs.txt`; where that says nothing, or the wrong thing, they were measured on
//! X-Plane 12.4.4 with its Cessna 172 SP.

/// How long this flight has lasted, seconds. It stands still in a pause and begins anew with
/// every flight.
pub(crate) const CLOCK: &str = "sim/time/total_flight_time_sec";
pub(crate) const PAUSED: &str = "sim/time/paused";
pub(crate) const REPLAY: &str = "sim/time/is_in_replay";
pub(crate) const DAY: &str = "sim/time/zulu_date_days";
pub(crate) const TIME: &str = "sim/time/zulu_time_sec";

pub(crate) const PITCH: &str = "sim/cockpit2/gauges/indicators/pitch_AHARS_deg_pilot";
pub(crate) const ROLL: &str = "sim/cockpit2/gauges/indicators/roll_AHARS_deg_pilot";
pub(crate) const HEADING: &str = "sim/cockpit2/gauges/indicators/heading_AHARS_deg_mag_pilot";
/// What the gyros feel, degrees per second: nose up, and nose right.
pub(crate) const PITCH_RATE: &str = "sim/flightmodel/position/Q";
pub(crate) const YAW_RATE: &str = "sim/flightmodel/position/R";
/// Positive while the seat pushes to the right, which displaces the ball to the left.
pub(crate) const SIDE_G: &str = "sim/flightmodel/forces/g_side";
pub(crate) const NORMAL_G: &str = "sim/flightmodel/forces/g_nrml";

pub(crate) const AIRSPEED: &str = "sim/cockpit2/gauges/indicators/airspeed_kts_pilot";
/// The standby altimeter and its own setting. The pilot's follows a new setting with a lag, so
/// that the pressure altitude reckoned back from it would jump whenever the crew sets it.
pub(crate) const ALTITUDE: &str = "sim/cockpit2/gauges/indicators/altitude_ft_stby";
pub(crate) const ALTITUDE_SETTING: &str =
    "sim/cockpit2/gauges/actuators/barometer_setting_in_hg_stby";
/// What the vane shows, degrees, and where this aircraft's stall warning comes on.
pub(crate) const INCIDENCE: &str = "sim/cockpit2/gauges/indicators/AoA_pilot";
pub(crate) const STALL_WARNING: &str = "sim/aircraft/overflow/acf_stall_warn_alpha";
pub(crate) const VANE_FAILED: &str = "sim/operation/failures/rel_AOA";
/// The second system, which has its own reference, tubes and ports.
pub(crate) const PITCH_2: &str = "sim/cockpit2/gauges/indicators/pitch_AHARS_deg_copilot";
pub(crate) const ROLL_2: &str = "sim/cockpit2/gauges/indicators/roll_AHARS_deg_copilot";
pub(crate) const HEADING_2: &str = "sim/cockpit2/gauges/indicators/heading_AHARS_deg_mag_copilot";
pub(crate) const AIRSPEED_2: &str = "sim/cockpit2/gauges/indicators/airspeed_kts_copilot";
pub(crate) const ALTITUDE_2: &str = "sim/cockpit2/gauges/indicators/altitude_ft_copilot";
pub(crate) const ALTITUDE_2_SETTING: &str =
    "sim/cockpit2/gauges/actuators/barometer_setting_in_hg_copilot";
/// What has failed: the attitude references, the air data computers and the magnetometer.
pub(crate) const AHRS_FAILED: &str = "sim/operation/failures/rel_g_arthorz";
pub(crate) const AHRS_2_FAILED: &str = "sim/operation/failures/rel_g_arthorz_2";
pub(crate) const ADC_FAILED: &str = "sim/operation/failures/rel_adc_comp";
pub(crate) const ADC_2_FAILED: &str = "sim/operation/failures/rel_adc_comp_2";
pub(crate) const MAGNETOMETER_FAILED: &str = "sim/operation/failures/rel_g_magmtr";
/// The satellite receiver, and its use of the corrections for a wide area.
pub(crate) const RECEIVER_FAILED: &str = "sim/operation/failures/rel_gps";
pub(crate) const CORRECTIONS_FAILED: &str = "sim/operation/failures/rel_gp";
/// A thing has failed while its dataref is this. The smaller numbers are of failures that are
/// yet to come.
pub(crate) const INOPERATIVE: f64 = 6.0;
pub(crate) const OUTSIDE_AIR: &str = "sim/cockpit2/temperature/outside_air_temp_degc";

pub(crate) const LATITUDE: &str = "sim/flightmodel/position/latitude";
pub(crate) const LONGITUDE: &str = "sim/flightmodel/position/longitude";
pub(crate) const ELEVATION: &str = "sim/flightmodel/position/elevation";
pub(crate) const GROUND_SPEED: &str = "sim/flightmodel/position/groundspeed";
pub(crate) const TRACK: &str = "sim/flightmodel/position/hpath";
pub(crate) const CLIMB: &str = "sim/flightmodel/position/local_vy";

pub(crate) const ON_GROUND: &str = "sim/flightmodel/failures/onground_any";
/// Outer, middle and inner.
pub(crate) const MARKERS: [&str; 3] = [
    "sim/cockpit2/radios/indicators/outer_marker_lit",
    "sim/cockpit2/radios/indicators/middle_marker_lit",
    "sim/cockpit2/radios/indicators/inner_marker_lit",
];
/// Each communication radio receives a transmission, X-Plane's own or that of a plugin.
pub(crate) const RECEIVING: [&str; 2] = ["sim/atc/com1_rx", "sim/atc/com2_rx"];
/// The pilot's voice goes out on it.
pub(crate) const TRANSMITTING: [&str; 2] = ["sim/atc/com1_tx", "sim/atc/com2_tx"];
/// The reply light of the transponder.
pub(crate) const REPLYING: &str = "sim/cockpit/radios/transponder_light";
/// The knob that dims the pilot's instruments, zero to one. X-Plane has 32 such knobs, and
/// this is the first; the others are what each aircraft makes of them.
pub(crate) const DIMMER: &str = "sim/cockpit2/switches/instrument_brightness_ratio[0]";
pub(crate) const FLAPS: &str = "sim/cockpit2/controls/flap_system_deploy_ratio";
pub(crate) const TRIM: &str = "sim/cockpit2/controls/elevator_trim";

pub(crate) const RPM: &str = "sim/cockpit2/engine/indicators/engine_speed_rpm[0]";
pub(crate) const MANIFOLD: &str = "sim/cockpit2/engine/indicators/MPR_in_hg[0]";
pub(crate) const FUEL_FLOW: &str = "sim/cockpit2/engine/indicators/fuel_flow_kg_sec[0]";
pub(crate) const FUEL_PRESSURE: &str = "sim/cockpit2/engine/indicators/fuel_pressure_psi[0]";
pub(crate) const OIL_PRESSURE: &str = "sim/cockpit2/engine/indicators/oil_pressure_psi[0]";
/// In the unit of the aircraft's own gauge, whatever its name says.
pub(crate) const OIL_TEMPERATURE: &str = "sim/cockpit2/engine/indicators/oil_temperature_deg_C[0]";
pub(crate) const OIL_IN_CELSIUS: &str = "sim/aircraft/engine/acf_oilT_is_C";
/// These are in Celsius in every aircraft; those that end in `deg_C` are not.
pub(crate) const HEADS: [&str; 4] = [
    "sim/cockpit2/engine/indicators/CHT_CYL_deg_cel[0]",
    "sim/cockpit2/engine/indicators/CHT_CYL_deg_cel[1]",
    "sim/cockpit2/engine/indicators/CHT_CYL_deg_cel[2]",
    "sim/cockpit2/engine/indicators/CHT_CYL_deg_cel[3]",
];
pub(crate) const EXHAUSTS: [&str; 4] = [
    "sim/cockpit2/engine/indicators/EGT_CYL_deg_cel[0]",
    "sim/cockpit2/engine/indicators/EGT_CYL_deg_cel[1]",
    "sim/cockpit2/engine/indicators/EGT_CYL_deg_cel[2]",
    "sim/cockpit2/engine/indicators/EGT_CYL_deg_cel[3]",
];
pub(crate) const TANKS: [&str; 2] = [
    "sim/cockpit2/fuel/fuel_quantity[0]",
    "sim/cockpit2/fuel/fuel_quantity[1]",
];
/// Either bus feeds the screen in X-Plane's cockpit. In an aircraft with one, the other has 0.
pub(crate) const BUSES: [&str; 2] = [
    "sim/cockpit2/electrical/bus_volts[0]",
    "sim/cockpit2/electrical/bus_volts[1]",
];
/// What flows into the battery; less than none while it is discharged. The generator's own never
/// tell of that.
pub(crate) const AMPS: &str = "sim/cockpit2/electrical/battery_amps[0]";

/// What the servos hold, for right and nose up. X-Plane adds it to the yoke while the flag for
/// its own autopilot is overridden.
pub(crate) const SERVO_ROLL: &str = "sim/joystick/servo_roll_ratio";
pub(crate) const SERVO_PITCH: &str = "sim/joystick/servo_pitch_ratio";
pub(crate) const OVERRIDE: &str = "sim/operation/override/override_autopilot";

/// The buttons on the yoke, as the plugin tells of them. X-Plane itself has none.
pub(crate) const BUTTONS: &str = sim3x_cockpit::xplane::yoke::BUTTONS;

/// Aircraft in the world, that of the pilot with them.
pub(crate) const AIRCRAFT: &str = "sim/cockpit2/tcas/indicators/tcas_num_acf";
/// Aircraft around whose reports are read.
pub(crate) const TRAFFIC: usize = 8;

const VANE: [&str; 3] = [INCIDENCE, STALL_WARNING, VANE_FAILED];
const SECOND: [&str; 6] = [
    PITCH_2,
    ROLL_2,
    HEADING_2,
    AIRSPEED_2,
    ALTITUDE_2,
    ALTITUDE_2_SETTING,
];
const FAILED: [&str; 7] = [
    RECEIVER_FAILED,
    CORRECTIONS_FAILED,
    AHRS_FAILED,
    AHRS_2_FAILED,
    ADC_FAILED,
    ADC_2_FAILED,
    MAGNETOMETER_FAILED,
];
const SINGLE: [&str; 44] = [
    CLOCK,
    PAUSED,
    REPLAY,
    DAY,
    TIME,
    PITCH,
    ROLL,
    HEADING,
    PITCH_RATE,
    YAW_RATE,
    SIDE_G,
    NORMAL_G,
    AIRSPEED,
    ALTITUDE,
    ALTITUDE_SETTING,
    OUTSIDE_AIR,
    LATITUDE,
    LONGITUDE,
    ELEVATION,
    GROUND_SPEED,
    TRACK,
    CLIMB,
    ON_GROUND,
    FLAPS,
    TRIM,
    RPM,
    MANIFOLD,
    FUEL_FLOW,
    FUEL_PRESSURE,
    OIL_PRESSURE,
    OIL_TEMPERATURE,
    OIL_IN_CELSIUS,
    BUSES[0],
    BUSES[1],
    AMPS,
    SERVO_ROLL,
    SERVO_PITCH,
    OVERRIDE,
    BUTTONS,
    AIRCRAFT,
    REPLYING,
    DIMMER,
    TANKS[0],
    TANKS[1],
];
const TARGET: [&str; 8] = [
    "modeS_id",
    "position/lat",
    "position/lon",
    "position/ele",
    "position/vertical_speed",
    "position/hpath",
    "position/V_msc",
    "position/weight_on_wheels",
];

/// What is read of a navigation receiver.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Receiver {
    /// The frequency it is tuned to, in units of 10 kHz.
    Frequency,
    /// What it receives: the sum of 4 for a VOR, 8 for a localizer with a glide slope, 16
    /// for one without and 32 for the slope. Nothing is 0.
    Kind,
    /// The magnetic bearing of the station.
    Bearing,
    /// The magnetic course of the localizer.
    Course,
    /// How far the glide slope's needle is down, in dots.
    SlopeDots,
    /// The glide slope's flag shows.
    SlopeFlag,
    /// It has a distance.
    HasDistance,
    /// The distance, nautical miles.
    Distance,
    /// A letter of the station's identifier.
    Letter(usize),
}

/// Letters of an identifier.
pub(crate) const LETTERS: usize = 4;

impl Receiver {
    const ALL: [Self; 8 + LETTERS] = [
        Self::Frequency,
        Self::Kind,
        Self::Bearing,
        Self::Course,
        Self::SlopeDots,
        Self::SlopeFlag,
        Self::HasDistance,
        Self::Distance,
        Self::Letter(0),
        Self::Letter(1),
        Self::Letter(2),
        Self::Letter(3),
    ];

    /// Its dataref for receiver `index`, counted from none.
    pub(crate) fn of(self, index: usize) -> String {
        let nav = format!("nav{}", index + 1);
        let indicators = format!("sim/cockpit2/radios/indicators/{nav}");
        match self {
            Self::Frequency => format!("sim/cockpit2/radios/actuators/{nav}_frequency_hz"),
            Self::Kind => format!("{indicators}_type"),
            Self::Bearing => format!("{indicators}_bearing_deg_mag"),
            Self::Course => format!("sim/cockpit/radios/{nav}_course_degm"),
            Self::SlopeDots => format!("{indicators}_vdef_dots_pilot"),
            Self::SlopeFlag => format!("{indicators}_flag_glideslope_mech"),
            Self::HasDistance => format!("{indicators}_has_dme"),
            Self::Distance => format!("{indicators}_dme_distance_nm"),
            Self::Letter(letter) => format!("{indicators}_nav_id[{letter}]"),
        }
    }
}

/// The dataref `name` of the aircraft around numbered `index`; the pilot's own is none.
pub(crate) fn target(index: usize, name: &str) -> String {
    format!("sim/cockpit2/tcas/targets/{name}[{index}]")
}

/// All that are read, in the order of their numbers.
pub(crate) fn all() -> Vec<String> {
    let single = SINGLE.iter().chain(&MARKERS).chain(&HEADS).chain(&EXHAUSTS);
    let single = single.chain(&VANE).chain(&SECOND).chain(&FAILED);
    let single = single.chain(&RECEIVING).chain(&TRANSMITTING);
    let mut paths: Vec<String> = single.map(ToString::to_string).collect();
    paths.extend((0..2).flat_map(|n| Receiver::ALL.map(|what| what.of(n))));
    paths.extend((1..=TRAFFIC).flat_map(|n| TARGET.map(|name| target(n, name))));
    paths
}
