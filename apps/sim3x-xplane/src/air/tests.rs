use std::time::{Duration, Instant};

use sim_air_link::{Cloud, Teller, Wind};
use sim3x_avionics::earth::LatLon;
use sim3x_beside::Simulator;

use super::*;
use crate::link::Link;

const PATIENCE: Duration = Duration::from_secs(10);
/// A thousand metres.
const ELEVATION_FT: f64 = 1_000.0 * FEET_PER_METRE;

/// The mast of an airport.
fn there() -> Place {
    Place::on_mast(LatLon::new(47.0, 11.0), ELEVATION_FT)
}

fn some_air() -> Air {
    let mut air = Air {
        temperature_c: 4.0,
        dewpoint_c: 5.0,
        sea_level_pa: 100_500.0,
        visibility_m: 5_000.0,
        precipitation_at_ground: 0.5,
        wind_from_deg: -90.0,
        wind_m_s: 10.0,
        ..Air::default()
    };
    let wind = |altitude_m, speed_m_s, gust_m_s| {
        Some(Wind {
            altitude_m,
            speed_m_s,
            gust_m_s,
            ..Wind::default()
        })
    };
    air.winds[0] = wind(4_000.0, 20.0, 60.0);
    air.winds[1] = wind(1_100.0, 10.0, 16.0);
    air
}

fn cloud(cover: f32, base_m: f32, top_m: f32) -> Option<Cloud> {
    Some(Cloud {
        cover,
        base_m,
        top_m,
        ..Cloud::default()
    })
}

#[test]
fn a_station_reads_the_wind_at_its_mast_and_the_clouds_above_itself() {
    let mut air = some_air();
    air.clouds = [
        cloud(1.0, 2_000.0, 3_000.0),
        cloud(0.5, 1_300.0, 1_500.0),
        // It ends below the airport.
        cloud(1.0, 200.0, 900.0),
    ];
    let read = reading(&air, &there());
    assert_eq!(read.wind_from_deg, 270.0);
    assert!((read.wind_kt - 19.44).abs() < 0.01);
    assert!((read.gust_kt - 31.1).abs() < 0.01, "{}", read.gust_kt);
    assert_eq!((read.temperature_c, read.dewpoint_c), (4.0, 4.0));
    let heights: Vec<_> = read.clouds.iter().map(|c| (c.cover, c.base_ft)).collect();
    let [(low, low_ft), (high, high_ft)] = heights.as_slice() else {
        panic!("{heights:?}");
    };
    assert_eq!((*low, *high), (SkyCover::Scattered, SkyCover::Overcast));
    assert!((low_ft - 984.25).abs() < 0.1 && (high_ft - 3_280.8).abs() < 0.1);
    // Nobody knows how much it is.
    assert_eq!(read.falling, None);
    // Fog stands on the ground.
    air.clouds = [cloud(1.0, 900.0, 1_100.0), None, None];
    assert_eq!(reading(&air, &there()).clouds[0].base_ft, 0.0);
    // The gusts of a wind far above are not those of the airport.
    air.winds[1] = None;
    let calm = reading(&air, &there());
    assert_eq!(calm.gust_kt, calm.wind_kt);
}

#[test]
fn the_top_is_that_of_the_highest_cloud_there_is() {
    let mut air = some_air();
    assert_eq!(cloud_top_ft(&air, &there()), None);
    air.clouds = [
        cloud(1.0, 2_000.0, 3_000.0),
        // Hardly a cloud.
        cloud(0.01, 8_000.0, 9_000.0),
        cloud(0.3, 1_300.0, 1_500.0),
    ];
    let top_ft = cloud_top_ft(&air, &there()).unwrap();
    assert!((top_ft - 9_842.5).abs() < 0.1, "{top_ft}");
    // All of them end below the airport.
    let high = Place::on_mast(there().at, 12_000.0);
    assert_eq!(cloud_top_ft(&air, &high), None);
}

#[test]
fn the_sky_is_covered_by_eighths() {
    for (part, word) in [
        (0.0, None),
        (0.05, None),
        (0.1, Some(SkyCover::Few)),
        (0.25, Some(SkyCover::Few)),
        (0.5, Some(SkyCover::Scattered)),
        (0.6, Some(SkyCover::Broken)),
        (0.9, Some(SkyCover::Broken)),
        (1.0, Some(SkyCover::Overcast)),
    ] {
        assert_eq!(cover(part), word, "{part}");
    }
}

/// Works until there is something. A datagram takes a moment, also on this computer.
fn at_last<T>(mut work: impl FnMut() -> Option<T>) -> T {
    let end = Instant::now() + PATIENCE;
    loop {
        if let Some(done) = work() {
            return done;
        }
        assert!(Instant::now() < end, "it never came");
        std::thread::yield_now();
    }
}

#[test]
fn the_plugin_is_asked_at_the_mast_and_a_late_answer_is_not_taken() {
    let xplane = "127.0.0.1:49000".parse().unwrap();
    let mut teller = Teller::open(0).unwrap();
    let mut link = AirLink::open(teller.address().unwrap(), xplane).unwrap();
    let place = |lat| Place::on_mast(LatLon::new(lat, 11.0), ELEVATION_FT);
    link.ask(place(47.0));
    let late = at_last(|| teller.question(Instant::now()));
    assert_eq!(
        (late.point.latitude_deg, late.point.longitude_deg),
        (47.0, 11.0)
    );
    assert!((late.point.altitude_m - 1_010.0).abs() < 1e-6);
    link.ask(place(48.0));
    teller.answer(&late, Some(&some_air()));
    let question = at_last(|| teller.question(Instant::now()));
    teller.answer(&question, None);
    let answer = at_last(|| link.answer());
    assert_eq!((answer.place, answer.reading), (place(48.0), None));
}

#[test]
fn the_link_with_x_plane_brings_the_air_too() {
    let mut teller = Teller::open(0).unwrap();
    // Nobody is there but the plugin.
    let xplane = "127.0.0.1:9".parse().unwrap();
    let mut link = Link::open(xplane, teller.address().unwrap()).unwrap();
    let place = there();
    assert_eq!(link.air(), None);
    link.ask_air(place);
    let question = at_last(|| teller.question(Instant::now()));
    let mut air = some_air();
    air.clouds[0] = cloud(1.0, 2_000.0, 3_000.0);
    teller.answer(&question, Some(&air));
    let answer = at_last(|| link.air());
    let expected = reading(&air, &place);
    assert_eq!((answer.place, answer.reading), (place, Some(expected)));
    assert_eq!(answer.cloud_top_ft, cloud_top_ft(&air, &place));
    assert!(answer.cloud_top_ft.is_some());
    // In the free air it is asked at the altitude itself.
    link.ask_air(Place::in_free_air(place.at, 9_000.0));
    let question = at_last(|| teller.question(Instant::now()));
    assert!((question.point.altitude_m - 2_743.2).abs() < 1e-6);
}

#[test]
fn an_x_plane_on_another_computer_is_not_asked() {
    let plugin = "127.0.0.1:46431".parse().unwrap();
    let elsewhere = "192.0.2.7:49000".parse().unwrap();
    assert!(AirLink::open(plugin, elsewhere).is_none());
}
