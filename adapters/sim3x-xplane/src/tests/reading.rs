//! What the avionics get from a datagram.

use sim3x_avionics::sensed::{NavGuidance, NavSignal, Sensed, Servos};

use super::{Datarefs, TODAY_S};
use crate::datarefs::{Receiver, all, target};
use crate::{Record, RecordError, Sensing, requests, silences};

fn sensed(datarefs: &Datarefs) -> Sensed {
    Sensing::default().sense(&datarefs.record(), Servos::default(), 1.0, 0.02)
}

fn near(is: f64, expected: f64) {
    assert!((is - expected).abs() < 1e-3, "{is}, not {expected}");
}

#[test]
fn every_reading_finds_its_place_unit_and_sign() {
    let sensed = sensed(&Datarefs::flying());
    let air = sensed.air.unwrap();
    near(air.ias_kt, 104.0);
    near(air.pressure_alt_ft, 3_450.0);
    assert_eq!(air.oat_c, Some(8.5));
    let attitude = sensed.attitude.unwrap();
    assert_eq!([attitude.pitch_deg, attitude.roll_deg], [2.5, -10.0]);
    assert_eq!(attitude.heading_deg, Some(57.0));
    near(attitude.lateral_g, 0.098);
    near(attitude.normal_g, 1.03);
    let gps = sensed.gps.unwrap();
    near(gps.at.lat_deg, 39.1295);
    near(gps.at.lon_deg, -75.466);
    near(gps.altitude_ft.unwrap(), 3_280.84);
    near(gps.ground_speed_kt, 97.192);
    near(gps.track_deg, 41.0);
    near(gps.vertical_fpm.unwrap(), 300.0);
    let engine = sensed.engine;
    assert_eq!(engine.rpm, Some(2_310.0));
    near(engine.cht_f[1].unwrap(), 190.5);
    near(engine.fuel_flow_gph.unwrap(), 10.0);
    near(engine.fuel_right_gal.unwrap(), 14.477);
    near(engine.flaps_deg.unwrap(), 10.0);
    near(engine.pitch_trim.unwrap(), 0.07);
    assert_eq!(sensed.nav, [None, None]);
    assert_eq!(sensed.traffic, Some(Vec::new()), "the pilot's own is none");
    assert!(!sensed.on_ground);
}

#[test]
fn the_ammeter_is_the_batterys_and_falls_below_none_without_the_alternator() {
    let mut datarefs = Datarefs::flying();
    for (battery, generator) in [(4.0, 14.0), (-12.5, 0.0)] {
        datarefs.set("sim/cockpit2/electrical/battery_amps[0]", battery);
        datarefs.set("sim/cockpit2/electrical/generator_amps[0]", generator);
        let amps = sensed(&datarefs).engine.amps;
        assert_eq!(amps, Some(f64::from(battery)));
    }
}

#[test]
fn the_oil_is_in_the_unit_of_the_aircrafts_gauge() {
    let mut datarefs = Datarefs::flying();
    near(sensed(&datarefs).engine.oil_f.unwrap(), 153.9);
    datarefs.set("sim/aircraft/engine/acf_oilT_is_C", 1.0);
    datarefs.set(
        "sim/cockpit2/engine/indicators/oil_temperature_deg_C[0]",
        100.0,
    );
    near(sensed(&datarefs).engine.oil_f.unwrap(), 212.0);
}

#[test]
fn a_banked_turn_is_felt_by_two_gyros() {
    let mut datarefs = Datarefs::flying();
    for (path, value) in [
        ("sim/cockpit2/gauges/indicators/roll_AHARS_deg_pilot", 19.0),
        ("sim/cockpit2/gauges/indicators/pitch_AHARS_deg_pilot", 0.0),
        ("sim/flightmodel/position/Q", 1.19),
        ("sim/flightmodel/position/R", 4.17),
    ] {
        datarefs.set(path, value);
    }
    // X-Plane's heading went round with 4.2 degrees a second, by a bank read off roughly.
    let rate = sensed(&datarefs).attitude.unwrap().turn_rate_dps;
    assert!((rate - 4.2).abs() < 0.2, "{rate}");
    datarefs.set("sim/flightmodel/position/Q", 0.0);
    datarefs.set("sim/flightmodel/position/R", -3.0);
    assert!(sensed(&datarefs).attitude.unwrap().turn_rate_dps < 0.0);
}

#[test]
fn the_pressure_altitude_does_not_depend_on_the_setting_of_the_altimeter() {
    // Altimeters with these settings, all at 4,000 ft of pressure altitude, on X-Plane 12.4.4.
    for (setting, indicated) in [(29.921_26, 4_000.0), (30.42, 4_458.0)] {
        let mut datarefs = Datarefs::flying();
        datarefs.set(
            "sim/cockpit2/gauges/actuators/barometer_setting_in_hg_stby",
            setting,
        );
        datarefs.set("sim/cockpit2/gauges/indicators/altitude_ft_stby", indicated);
        let altitude = sensed(&datarefs).air.unwrap().pressure_alt_ft;
        assert!((altitude - 4_000.0).abs() < 2.0, "{setting}: {altitude}");
    }
}

#[test]
fn the_vertical_speed_is_that_of_the_pressure_altitude() {
    let mut sensing = Sensing::default();
    let mut datarefs = Datarefs::flying();
    let mut climb = |altitude: f32| {
        datarefs.set("sim/cockpit2/gauges/indicators/altitude_ft_stby", altitude);
        let sensed = sensing.sense(&datarefs.record(), Servos::default(), 1.0, 0.05);
        sensed.air.unwrap().vs_fpm
    };
    let last = (0_u16..200).map(|n| climb(3_000.0 + 0.5 * f32::from(n)));
    let last = last.last().unwrap();
    assert!((last - 600.0).abs() < 5.0, "{last}");
    near(climb(9_000.0), 300.0);
}

/// A real unit has been running before. The satellites tell of 300 feet a minute.
#[test]
fn the_vertical_speed_begins_with_that_of_the_satellites() {
    let gauges = "sim/cockpit2/gauges/indicators";
    let mut datarefs = both();
    let mut sensing = Sensing::default();
    let mut climb = |datarefs: &Datarefs| {
        let sensed = sensing.sense(&datarefs.record(), Servos::default(), 1.0, 0.05);
        [sensed.air, sensed.standby.unwrap().air].map(|air| air.unwrap().vs_fpm)
    };
    let put = |datarefs: &mut Datarefs, feet: f32| {
        for name in ["altitude_ft_stby", "altitude_ft_copilot"] {
            datarefs.set(&format!("{gauges}/{name}"), feet);
        }
    };
    let both_near = |told: [f64; 2], expected: [f64; 2]| {
        for (told, expected) in told.into_iter().zip(expected) {
            near(told, expected);
        }
    };
    // The standby instrument hears no satellites.
    both_near(climb(&datarefs), [300.0, 0.0]);
    // From then on it goes by the pressure alone.
    datarefs.set("sim/flightmodel/position/local_vy", -50.0);
    both_near(climb(&datarefs), [275.0, 0.0]);
    datarefs.set("sim/flightmodel/position/local_vy", 1.524);
    put(&mut datarefs, 9_000.0);
    both_near(climb(&datarefs), [300.0, 0.0]);
    // Without a fix there is nothing to begin with, and both measure for half a second.
    datarefs.set("sim/operation/failures/rel_gps", 6.0);
    put(&mut datarefs, 3_000.0);
    both_near(climb(&datarefs), [0.0; 2]);
    let mut told = [0.0; 2];
    for frame in 1_u8..=11 {
        put(&mut datarefs, 3_000.0 + 0.5 * f32::from(frame));
        told = climb(&datarefs);
    }
    both_near(told, [600.0; 2]);
}

#[test]
fn the_gauge_warns_of_the_stall_where_the_aircraft_does() {
    let mut datarefs = Datarefs::flying();
    let aoa = |datarefs: &Datarefs| sensed(datarefs).air.unwrap().aoa;
    assert_eq!(aoa(&datarefs), None, "the aircraft tells of no stall");
    datarefs.set("sim/aircraft/overflow/acf_stall_warn_alpha", 14.0);
    for (angle, part) in [(14.0, 0.85), (6.5, 0.45), (-1.937_5, 0.0), (-4.75, -0.15)] {
        datarefs.set("sim/cockpit2/gauges/indicators/AoA_pilot", angle);
        near(aoa(&datarefs).unwrap(), part);
    }
    datarefs.set("sim/cockpit2/gauges/indicators/AoA_pilot", 80.0);
    assert_eq!(aoa(&datarefs), Some(2.0));
    // On the ground the vane hangs down, which is no failure.
    datarefs.set("sim/cockpit2/gauges/indicators/airspeed_kts_pilot", 10.0);
    assert_eq!(aoa(&datarefs), Some(0.0));
    datarefs.set("sim/operation/failures/rel_AOA", 6.0);
    assert_eq!(aoa(&datarefs), None);
}

/// Steady flight of X-Plane 12.4.4's Cessna at 1 g with the flaps up: knots, and what the vane
/// showed. Its stall warning comes at 12 degrees, and it stalls at 48 kt.
#[test]
fn the_gauge_shows_the_share_of_the_lift_that_the_wing_gives() {
    let mut datarefs = Datarefs::flying();
    datarefs.set("sim/aircraft/overflow/acf_stall_warn_alpha", 12.0);
    let mut shown = |knots: f32, vane: f32| {
        datarefs.set("sim/cockpit2/gauges/indicators/airspeed_kts_pilot", knots);
        datarefs.set("sim/cockpit2/gauges/indicators/AoA_pilot", vane);
        sensed(&datarefs).air.unwrap().aoa.unwrap()
    };
    for (knots, vane) in [(62.4, 6.02), (80.0, 1.72), (90.0, 0.6), (100.0, -0.12)] {
        // It was lighter than the aircraft that stalls at that speed, by up to a fifth.
        let share = (48.0 / f64::from(knots)).powi(2);
        let lightest = 0.8 * share - 0.02;
        let part = shown(knots, vane);
        assert!((lightest..share + 0.02).contains(&part), "{knots}: {part}");
    }
}

/// The second system beside the first, each a little off in its own way.
fn both() -> Datarefs {
    let mut datarefs = Datarefs::flying();
    for (name, value) in [
        ("indicators/pitch_AHARS_deg_copilot", 2.8),
        ("indicators/roll_AHARS_deg_copilot", -10.4),
        ("indicators/heading_AHARS_deg_mag_copilot", 58.5),
        ("indicators/airspeed_kts_copilot", 103.0),
        ("indicators/altitude_ft_copilot", 3_465.0),
        ("actuators/barometer_setting_in_hg_copilot", 29.921_26),
    ] {
        datarefs.set(&format!("sim/cockpit2/gauges/{name}"), value);
    }
    datarefs
}

#[test]
fn the_second_system_is_the_standby_instrument() {
    assert_eq!(
        sensed(&Datarefs::flying()).standby,
        None,
        "X-Plane has none"
    );
    let standby = sensed(&both()).standby.unwrap();
    let (air, attitude) = (standby.air.unwrap(), standby.attitude.unwrap());
    near(air.ias_kt, 103.0);
    near(air.pressure_alt_ft, 3_465.0);
    near(attitude.pitch_deg, 2.8);
    near(attitude.roll_deg, -10.4);
    near(attitude.heading_deg.unwrap(), 58.5);
    near(standby.baro_inhg.unwrap(), 29.921_26);
}

#[test]
fn what_fails_in_x_plane_gives_nothing_and_the_other_goes_on() {
    let with = |name: &str, state: f32| {
        let mut datarefs = both();
        datarefs.set(&format!("sim/operation/failures/{name}"), state);
        let sensed = sensed(&datarefs);
        let standby = sensed.standby.unwrap();
        let heading = sensed.attitude.and_then(|attitude| attitude.heading_deg);
        [
            sensed.attitude.is_some(),
            sensed.air.is_some(),
            standby.attitude.is_some(),
            standby.air.is_some(),
            heading.is_some(),
        ]
    };
    assert_eq!(with("rel_g_arthorz", 1.0), [true; 5], "it may fail later");
    let failed = |name| with(name, 6.0);
    assert_eq!(failed("rel_g_arthorz"), [false, true, true, true, false]);
    assert_eq!(failed("rel_adc_comp"), [true, false, true, true, true]);
    assert_eq!(failed("rel_g_arthorz_2"), [true, true, false, true, true]);
    assert_eq!(failed("rel_adc_comp_2"), [true, true, true, false, true]);
    assert_eq!(failed("rel_g_magmtr"), [true, true, true, true, false]);
}

#[test]
fn a_receiver_that_fails_in_x_plane_has_no_position_or_a_worse_one() {
    let mut datarefs = Datarefs::flying();
    let fix = sensed(&datarefs).gps.unwrap();
    assert!(fix.augmented);
    datarefs.set("sim/operation/failures/rel_gp", 6.0);
    let worse = sensed(&datarefs).gps.unwrap();
    assert!(!worse.augmented && worse.accuracy_ft > fix.accuracy_ft);
    datarefs.set("sim/operation/failures/rel_gps", 6.0);
    assert_eq!(sensed(&datarefs).gps, None);
}

/// The altimeter's needle travels to a new setting. The pressure has not changed.
#[test]
fn a_new_setting_of_the_standby_altimeter_is_no_other_altitude() {
    let mut sensing = Sensing::default();
    let mut datarefs = both();
    let mut altitude = |setting: f32, indicated: f32| {
        let gauges = "sim/cockpit2/gauges";
        datarefs.set(
            &format!("{gauges}/actuators/barometer_setting_in_hg_copilot"),
            setting,
        );
        datarefs.set(
            &format!("{gauges}/indicators/altitude_ft_copilot"),
            indicated,
        );
        let sensed = sensing.sense(&datarefs.record(), Servos::default(), 1.0, 0.05);
        sensed.standby.unwrap().air.unwrap().pressure_alt_ft
    };
    near(altitude(29.921_26, 4_000.0), 4_000.0);
    for travelled in 0_u8..=20 {
        let now = altitude(30.42, 4_000.0 + 458.0 / 20.0 * f32::from(travelled));
        assert!((now - 4_000.0).abs() < 2.0, "{travelled}: {now}");
    }
    let later = (0..40).map(|_| altitude(30.42, 4_958.0)).last().unwrap();
    assert!((later - 4_500.0).abs() < 2.0, "{later}");
}

#[test]
fn the_year_is_the_one_that_is_nearest_to_today() {
    let mut datarefs = Datarefs::flying();
    // 24 December 2026, 17:00.
    assert_eq!(sensed(&datarefs).utc_s, Some(1_798_131_600.0));
    datarefs.set("sim/time/zulu_date_days", 1.0);
    datarefs.set("sim/time/zulu_time_sec", 0.0);
    // 2 January 2027.
    assert_eq!(sensed(&datarefs).utc_s, Some(1_798_848_000.0));
}

fn localizer() -> [(Receiver, f32); 6] {
    [
        (Receiver::Frequency, 10_995.0),
        (Receiver::Kind, 40.0),
        (Receiver::Bearing, 13.138),
        (Receiver::Course, 14.71),
        (Receiver::SlopeDots, 1.57),
        (Receiver::SlopeFlag, 0.0),
    ]
}

const RANGE: [(Receiver, f32); 5] = [
    (Receiver::Frequency, 11_400.0),
    (Receiver::Kind, 4.0),
    (Receiver::Bearing, 355.56),
    (Receiver::HasDistance, 1.0),
    (Receiver::Distance, 34.26),
];

#[test]
fn a_localizer_and_a_range_guide_as_the_avionics_expect() {
    let mut datarefs = Datarefs::flying();
    datarefs.receiver(0, &localizer(), "IDOV");
    datarefs.receiver(1, &RANGE, "DQO");
    let [localizer, range] = sensed(&datarefs).nav.map(Option::unwrap);
    assert_eq!((localizer.khz, localizer.ident.as_str()), (109_950, "IDOV"));
    let NavGuidance::Localizer {
        course_deg,
        right_deg,
        up_deg,
    } = localizer.guidance
    else {
        panic!("{localizer:?}")
    };
    near(course_deg, 14.71);
    // It was flown there: the beam 1.6 degrees to the left and the slope half a degree below.
    near(right_deg, -1.572);
    near(up_deg.unwrap(), -0.439_6);
    assert_eq!(localizer.dme_nm, None);
    assert_eq!((range.khz, range.ident.as_str()), (114_000, "DQO"));
    let NavGuidance::Vor { radial_deg } = range.guidance else {
        panic!("{range:?}")
    };
    near(radial_deg, 175.56);
    near(range.dme_nm.unwrap(), 34.26);
}

#[test]
fn neither_a_flagged_slope_nor_the_beam_behind_the_station_is_flown() {
    let mut datarefs = Datarefs::flying();
    datarefs.receiver(0, &localizer(), "IDOV");
    datarefs.receiver(0, &[(Receiver::SlopeFlag, 1.0)], "IDOV");
    let [heard, _] = sensed(&datarefs).nav;
    let guidance = heard.unwrap().guidance;
    assert!(matches!(
        guidance,
        NavGuidance::Localizer { up_deg: None, .. }
    ));
    datarefs.receiver(0, &[(Receiver::Bearing, 194.0)], "IDOV");
    assert_eq!(sensed(&datarefs).nav, [None, None]);
}

/// X-Plane kept the letters and the kind of the station before for seconds, and its needles
/// travelled.
#[test]
fn after_tuning_the_station_before_is_not_heard_on_the_new_frequency() {
    let mut sensing = Sensing::default();
    let mut datarefs = Datarefs::flying();
    let mut hears = |parts: &[(Receiver, f32)], ident: &str, seconds: usize| -> Vec<NavSignal> {
        datarefs.receiver(1, parts, ident);
        let frames = (0..seconds * 20).filter_map(|_| {
            let sensed = sensing.sense(&datarefs.record(), Servos::default(), 1.0, 0.05);
            let [_, second] = sensed.nav;
            second
        });
        frames.collect()
    };
    assert_eq!(hears(&RANGE, "DQO", 1).len(), 20, "at once after the start");
    let other = [(Receiver::Frequency, 11_340.0)];
    assert_eq!(hears(&other, "DQO", 4), [], "still the letters before");
    let heard = hears(&other, "CYN", 1);
    assert!(heard.iter().all(|signal| signal.ident == "CYN") && !heard.is_empty());
    let same = [(Receiver::Frequency, 11_110.0)];
    assert_eq!(hears(&same, "CYN", 9), []);
    assert!(!hears(&same, "CYN", 3).is_empty(), "it has them, too");
}

#[test]
fn a_blinking_marker_is_received_until_it_stays_dark() {
    let mut sensing = Sensing::default();
    let mut datarefs = Datarefs::flying();
    let mut hears = |lit: f32, dt_s| {
        datarefs.set("sim/cockpit2/radios/indicators/middle_marker_lit", lit);
        let sensed = sensing.sense(&datarefs.record(), Servos::default(), 1.0, dt_s);
        sensed.marker
    };
    assert_eq!(hears(0.0, 0.02), None);
    assert_eq!(hears(1.0, 0.02), Some(1));
    assert_eq!(hears(0.0, 0.4), Some(1), "between two blinks");
    assert_eq!(hears(0.0, 0.4), None);
}

#[test]
fn the_radios_tell_what_they_do() {
    let mut datarefs = Datarefs::flying();
    let told = |datarefs: &Datarefs| {
        let sensed = sensed(datarefs);
        let com = [sensed.com_receiving, sensed.com_transmitting];
        (com, sensed.units.replying)
    };
    assert_eq!(told(&datarefs), ([[false; 2]; 2], false));
    datarefs.set("sim/atc/com2_rx", 1.0);
    datarefs.set("sim/atc/com1_tx", 1.0);
    assert_eq!(told(&datarefs), ([[false, true], [true, false]], false));
    datarefs.set("sim/cockpit/radios/transponder_light", 1.0);
    assert!(told(&datarefs).1);
}

#[test]
fn the_knob_that_dims_the_instruments_reaches_the_display() {
    let mut datarefs = Datarefs::flying();
    for (knob, dimmer) in [(0.0, 0.0), (0.25, 0.25), (1.0, 1.0), (1.5, 1.0)] {
        datarefs.set("sim/cockpit2/switches/instrument_brightness_ratio[0]", knob);
        assert_eq!(sensed(&datarefs).light_bus, Some(dimmer));
    }
}

#[test]
fn the_avionics_hear_the_aircraft_around() {
    let mut datarefs = Datarefs::flying();
    datarefs.set("sim/cockpit2/tcas/indicators/tcas_num_acf", 2.0);
    for (name, value) in [
        ("modeS_id", f32::from(0xBEEF_u16)),
        ("position/lat", 39.2),
        ("position/lon", -75.4),
        ("position/ele", 1_250.0),
        ("position/vertical_speed", -500.0),
        ("position/hpath", 210.0),
        ("position/V_msc", 60.0),
    ] {
        datarefs.set(&target(1, name), value);
    }
    let heard = sensed(&datarefs).traffic.unwrap();
    let [other] = heard.as_slice() else {
        panic!("{heard:?}")
    };
    assert_eq!(other.ident, "00BEEF");
    // It is 250 m above the pilot's own aircraft, whose pressure altitude is 3,450 ft.
    near(other.altitude_ft.unwrap(), 4_270.21);
    near(other.ground_speed_kt, 116.631);
    assert_eq!((other.vs_fpm, other.track_deg), (-500.0, Some(210.0)));
    assert!(!other.on_ground);
}

/// An aircraft beside the pilot's own is level with it, whatever the pressure of the day is.
#[test]
fn the_altitude_of_another_aircraft_is_that_of_its_transponder() {
    let mut datarefs = Datarefs::flying();
    datarefs.set("sim/cockpit2/tcas/indicators/tcas_num_acf", 2.0);
    datarefs.set(&target(1, "position/ele"), 1_000.0);
    datarefs.set(
        "sim/cockpit2/gauges/actuators/barometer_setting_in_hg_stby",
        29.42,
    );
    let level = |datarefs: &Datarefs| {
        let sensed = sensed(datarefs);
        let its = sensed.traffic.unwrap().remove(0).altitude_ft;
        (its.unwrap(), sensed.air.map(|air| air.pressure_alt_ft))
    };
    let (its, own) = level(&datarefs);
    near(its, own.unwrap());
    // Its transponder does not need the pilot's air data computer.
    datarefs.set("sim/operation/failures/rel_adc_comp", 6.0);
    assert_eq!(level(&datarefs), (its, None));
}

#[test]
fn an_aircraft_that_stands_on_its_wheels_is_on_the_ground() {
    let mut datarefs = Datarefs::flying();
    datarefs.set("sim/cockpit2/tcas/indicators/tcas_num_acf", 3.0);
    datarefs.set(&target(2, "position/weight_on_wheels"), 1.0);
    let heard = sensed(&datarefs).traffic.unwrap();
    let on_ground: Vec<bool> = heard.iter().map(|one| one.on_ground).collect();
    assert_eq!(on_ground, [false, true]);
}

#[test]
fn all_is_asked_for_once_and_fits_one_datagram() {
    let paths = all();
    // X-Plane 12.4.4 sends up to 183 in one, and the rest in another.
    assert!(paths.len() <= 183, "{}", paths.len());
    let mut once = paths.clone();
    once.sort();
    once.dedup();
    assert_eq!(once.len(), paths.len());
    let [asked, ended] = [requests(), silences()].map(|all| all.concat());
    assert_eq!(asked.len(), paths.len() * 413);
    assert_eq!(asked[5..9], 150_u32.to_le_bytes());
    assert_eq!(ended[5..9], 0_u32.to_le_bytes());
}

#[test]
fn a_datagram_that_is_not_whole_or_not_ours_is_refused() {
    let whole = Datarefs::flying().datagram();
    let without = [&whole[..5], &whole[21..]].concat();
    let refused = Record::read(&without, TODAY_S);
    let missing = vec![0, 1];
    assert_eq!(refused, Err(RecordError::Incomplete { missing }));
    for foreign in [&b"BECN\0"[..], b"RREF,", &whole[..whole.len() - 3]] {
        let refused = Record::read(foreign, TODAY_S);
        assert!(matches!(refused, Err(RecordError::Foreign { .. })));
    }
}
