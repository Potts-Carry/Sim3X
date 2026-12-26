//! Asks the plugin in a running simulator for its air around a place, and writes a table: how
//! far away it is known, how long an answer takes, and what the numbers are. It changes nothing.
//!
//! `cargo run -p sim-air-link --example ask_air -- LATITUDE LONGITUDE [ALTITUDE_M] [PORT]`

use std::io::{Write, stdout};
use std::net::Ipv4Addr;
use std::time::{Duration, Instant};

use sim_air_link::{Air, Asker, DEFAULT_PORT, Point};

/// How far away it asks, nautical miles, to the north and to the east.
const NM: [f64; 11] = [
    0.0, 10.0, 20.0, 30.0, 45.0, 60.0, 90.0, 120.0, 180.0, 300.0, 600.0,
];
/// The heights it asks for over the place itself, metres.
const HEIGHTS_M: [f64; 8] = [
    0.0, 150.0, 500.0, 1_000.0, 2_000.0, 4_000.0, 8_000.0, 12_000.0,
];
const PATIENCE: Duration = Duration::from_secs(3);

fn main() -> std::io::Result<()> {
    let given: Vec<f64> = std::env::args().skip(1).flat_map(|a| a.parse()).collect();
    let (&[latitude_deg, longitude_deg], more) = given
        .split_first_chunk::<2>()
        .ok_or_else(|| std::io::Error::other("give a latitude and a longitude in degrees"))?;
    let altitude_m = more.first().copied().unwrap_or(100.0);
    let port = more.get(1).map_or(DEFAULT_PORT, |port| *port as u16);
    let mut asker = Asker::open((Ipv4Addr::LOCALHOST, port).into())?;
    let point = |north_nm: f64, east_nm: f64, altitude_m| Point {
        latitude_deg: latitude_deg + north_nm / 60.0,
        longitude_deg: longitude_deg + east_nm / 60.0 / latitude_deg.to_radians().cos(),
        altitude_m,
    };
    for nm in NM {
        ask(
            &mut asker,
            &format!("{nm} NM north"),
            &point(nm, 0.0, altitude_m),
        )?;
        ask(
            &mut asker,
            &format!("{nm} NM east"),
            &point(0.0, nm, altitude_m),
        )?;
    }
    for height_m in HEIGHTS_M {
        let name = format!("{height_m} m up");
        ask(&mut asker, &name, &point(0.0, 0.0, altitude_m + height_m))?;
    }
    Ok(())
}

fn ask(asker: &mut Asker, name: &str, point: &Point) -> std::io::Result<()> {
    let began = Instant::now();
    let number = asker.ask(point);
    let answer = loop {
        if let Some(answer) = asker.answer().filter(|answer| answer.number == number) {
            break Some(answer);
        }
        if began.elapsed() > PATIENCE {
            break None;
        }
        std::thread::sleep(Duration::from_millis(1));
    };
    let ms = began.elapsed().as_millis();
    let mut out = stdout().lock();
    match answer {
        None => writeln!(out, "{name}: no answer"),
        Some(answer) => match answer.air {
            None => writeln!(out, "{name}: not known, {ms} ms"),
            Some(air) => write_air(&mut out, &format!("{name}: {ms} ms"), &air),
        },
    }
}

fn write_air(out: &mut impl Write, name: &str, air: &Air) -> std::io::Result<()> {
    writeln!(
        out,
        "{name}, reported {}: {} C, dew {} C, {} Pa, sea level {} Pa, visibility {} m, \
         precipitation {} and at the ground {}, wind {} at {} m/s, turbulence {}",
        air.is_reported,
        air.temperature_c,
        air.dewpoint_c,
        air.pressure_pa,
        air.sea_level_pa,
        air.visibility_m,
        air.precipitation,
        air.precipitation_at_ground,
        air.wind_from_deg,
        air.wind_m_s,
        air.turbulence,
    )?;
    for wind in air.winds.iter().flatten() {
        writeln!(out, "    {wind:?}")?;
    }
    for cloud in air.clouds.iter().flatten() {
        writeln!(out, "    {cloud:?}")?;
    }
    Ok(())
}
