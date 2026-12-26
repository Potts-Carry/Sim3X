//! The simulator's air on its way to the avionics.

use sim3x_avionics::demo::World;
use sim3x_avionics::sensed::failures::{DataLinkFailure, Failure};
use sim3x_stations::Reading;

use super::*;

/// The second of July 2026, 13:46.
const UTC_S: f64 = 1_783_000_000.0;

fn windy(place: Place) -> Answer {
    let reading = Reading {
        wind_from_deg: 90.0,
        wind_kt: 12.0,
        gust_kt: 12.0,
        visibility_m: 9_000.0,
        sea_level_pa: 101_325.0,
        temperature_c: 15.0,
        dewpoint_c: 10.0,
        falling: None,
        clouds: Vec::new(),
    };
    Answer {
        place,
        reading: Some(reading),
        cloud_top_ft: Some(9_000.0),
    }
}

/// Over a country with airports, where the data link fails or not.
fn over_land(failures: Vec<PlannedFailure>) -> Bench {
    let mut bench = Bench::with("127.0.0.1:0".parse().unwrap(), failures);
    bench.host.deck.restart_with(Box::new(World::country()));
    bench.sensed.utc_s = Some(UTC_S);
    bench.sensed.weather = None;
    bench.sensed.data_link.uplink = false;
    bench.sensed.data_link.stations.clear();
    bench
}

impl Bench {
    fn reports(&self) -> usize {
        let weather = self.host.suite().sensed.weather.as_ref();
        weather.map_or(0, |weather| weather.metars.len())
    }
}

#[test]
fn the_avionics_get_the_air_that_the_simulator_tells_of() {
    let mut bench = over_land(Vec::new());
    bench.fly(2.0);
    assert_eq!(bench.reports(), 0, "it told nothing yet");
    let link = &bench.host.suite().sensed.data_link;
    assert!(
        link.uplink && !link.stations.is_empty(),
        "they send no weather"
    );
    bench.fake.0.borrow_mut().tells = Some(windy);
    bench.fly(5.0);
    let there = bench.reports();
    assert!(there > 1, "{there}");
    let sensed = &bench.host.suite().sensed;
    assert!(sensed.data_link.uplink && !sensed.data_link.stations.is_empty());
    // It stays through a late frame.
    bench.now += FRAME;
    bench.host.step_blocking(bench.now).unwrap();
    assert_eq!(bench.reports(), there);
}

#[test]
fn a_data_link_that_has_failed_asks_for_nothing() {
    let failed = PlannedFailure {
        failure: Failure::DataLink(DataLinkFailure::Lost),
        after_s: 0.0,
    };
    let mut bench = over_land(vec![failed]);
    bench.fake.0.borrow_mut().tells = Some(windy);
    bench.fly(5.0);
    assert_eq!(bench.reports(), 0);
    assert!(!bench.host.suite().sensed.data_link.uplink);
}
