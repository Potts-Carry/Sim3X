use sim3x_avionics::demo::{FIELD, World};
use sim3x_avionics::sensed::{AloftStation, GpsFix, WeatherGrid};
use sim3x_stations::reporting;

use super::*;

const UTC_S: f64 = 1_783_000_000.0;
const STEP_S: f64 = 0.1;

/// The receiver over an airport, and a simulator that tells of its air or does not.
struct Bench {
    receiver: Receiver,
    world: World,
    utc_s: f64,
    /// What the simulator answers. Nothing if it has none for it.
    tells: fn(Place) -> Option<Answer>,
    is_deaf: bool,
    asked: Vec<Place>,
}

fn windy(place: Place) -> Option<Answer> {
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
    Some(Answer {
        place,
        reading: Some(reading),
        cloud_top_ft: Some(9_000.0),
    })
}

fn unknown(place: Place) -> Option<Answer> {
    Some(Answer {
        place,
        reading: None,
        cloud_top_ft: None,
    })
}

fn silent(_: Place) -> Option<Answer> {
    None
}

impl Bench {
    fn new(tells: fn(Place) -> Option<Answer>) -> Self {
        Self {
            receiver: Receiver::default(),
            world: World::country(),
            utc_s: UTC_S,
            tells,
            is_deaf: false,
            asked: Vec::new(),
        }
    }

    /// Goes on for `seconds`, and gives what is sensed at their end.
    fn on(&mut self, seconds: f64) -> Sensed {
        let mut last = Sensed::default();
        for _ in 0..(seconds / STEP_S).round() as u32 {
            self.utc_s += STEP_S;
            last = Sensed {
                utc_s: Some(self.utc_s),
                gps: Some(GpsFix {
                    at: FIELD,
                    altitude_ft: Some(8_000.0),
                    ..GpsFix::default()
                }),
                ..Sensed::default()
            };
            self.receiver
                .receive(&mut last, self.is_deaf, STEP_S, &self.world);
            if let Some(place) = self.receiver.asks() {
                assert_eq!(self.receiver.asks(), None, "it asks twice at once");
                self.asked.push(place);
                if let Some(answer) = (self.tells)(place) {
                    self.receiver.hear(answer);
                }
            }
        }
        last
    }
}

/// How often the simulator of `bench` was asked for its air at `at`.
fn asked_at(bench: &Bench, at: LatLon) -> usize {
    bench.asked.iter().filter(|place| place.at == at).count()
}

fn age_min(sensed: &Sensed) -> f64 {
    let weather = sensed.weather.as_ref().unwrap();
    weather.age_min(WeatherProduct::Metar).unwrap()
}

#[test]
fn the_airports_report_the_air_that_the_simulator_tells_of() {
    let mut bench = Bench::new(windy);
    let sensed = bench.on(10.0);
    let metars = sensed.weather.as_ref().unwrap().metars.clone();
    let stations = reporting(FIELD, &bench.world);
    assert_eq!(metars.len(), stations.len());
    assert!(metars.iter().all(|metar| metar.text.contains("09012KT")));
    assert_eq!(metars[0].ident, *stations[0].ident, "the nearest first");
    assert!(sensed.data_link.uplink && !sensed.data_link.stations.is_empty());
    // Every airport is asked for once, until the next reports are due.
    let each = |bench: &Bench, times| {
        let mut all = stations.iter();
        all.all(|station| asked_at(bench, station.at) == times)
    };
    assert!(each(&bench, 1));
    assert!((4.5..5.0).contains(&age_min(&bench.on(285.0))));
    assert!(each(&bench, 1));
    assert!(age_min(&bench.on(15.0)) < 0.5);
    assert!(each(&bench, 2));
}

#[test]
fn without_the_simulators_air_the_stations_are_heard_and_send_no_weather() {
    type Tells = fn(Place) -> Option<Answer>;
    // One that knows nothing is asked once for each place.
    let simulators: [(Tells, usize); 2] = [(silent, 12), (unknown, usize::MAX)];
    for (tells, most) in simulators {
        let mut bench = Bench::new(tells);
        let sensed = bench.on(60.0);
        assert_eq!(sensed.weather, None);
        assert!(sensed.data_link.uplink && !sensed.data_link.stations.is_empty());
        // A simulator that says nothing is not asked again and again.
        assert!((1..=most).contains(&bench.asked.len()), "{:?}", bench.asked);
        let times = |place: &Place| bench.asked.iter().filter(|other| *other == place).count();
        let again = bench.asked.iter().find(|place| times(place) > 1);
        assert!(most < usize::MAX || again.is_none(), "{again:?}");
    }
}

#[test]
fn a_simulator_that_begins_to_tell_later_is_heard() {
    let mut bench = Bench::new(silent);
    assert_eq!(bench.on(30.0).weather, None);
    bench.tells = windy;
    assert!(bench.on(30.0).weather.is_some());
}

#[test]
fn what_was_received_grows_old_when_nobody_tells_any_more() {
    let mut bench = Bench::new(windy);
    bench.on(10.0);
    bench.tells = silent;
    let sensed = bench.on(400.0);
    assert!(age_min(&sensed) > 6.0);
    assert!(sensed.data_link.uplink, "the station is still there");
}

#[test]
fn no_station_is_claimed_where_none_is_known_to_stand_or_the_receiver_is_deaf() {
    let mut bench = Bench::new(silent);
    bench.is_deaf = true;
    assert_eq!(bench.on(10.0).data_link, Sensed::default().data_link);
    let mut bench = Bench::new(silent);
    bench.world = World::default();
    assert_eq!(bench.on(10.0).data_link, Sensed::default().data_link);
}

#[test]
fn a_deaf_receiver_asks_for_nothing_and_begins_anew() {
    let mut bench = Bench::new(windy);
    bench.is_deaf = true;
    assert_eq!(bench.on(30.0).weather, None);
    assert_eq!(bench.asked, []);
    bench.is_deaf = false;
    assert!(bench.on(30.0).weather.is_some());
}

#[test]
fn an_answer_to_another_question_is_not_taken() {
    let mut bench = Bench::new(|place| {
        let elsewhere = Place {
            elevation_ft: place.elevation_ft + 1.0,
            ..place
        };
        windy(elsewhere)
    });
    assert_eq!(bench.on(60.0).weather, None);
}

#[test]
fn going_back_in_time_forgets_what_was_observed_later() {
    let mut bench = Bench::new(windy);
    assert!(bench.on(10.0).weather.is_some());
    bench.utc_s -= 3_600.0;
    bench.tells = silent;
    assert_eq!(bench.on(1.0).weather, None);
    bench.tells = windy;
    assert!(bench.on(30.0).weather.is_some());
}

/// The wind is a knot for every thousand feet, and it gets colder by two degrees.
fn layered(place: Place) -> Option<Answer> {
    let thousands = place.altitude_m() * FEET_PER_METRE / 1_000.0;
    let mut answer = windy(place)?;
    let reading = answer.reading.as_mut()?;
    reading.wind_kt = thousands;
    reading.temperature_c = 15.0 - 2.0 * thousands;
    Some(answer)
}

/// The winds aloft of `bench` over the place nearest to the airport.
fn aloft_near(bench: &mut Bench) -> AloftStation {
    let stations = bench.on(60.0).weather.unwrap().aloft.of;
    assert_eq!(stations.len(), 9);
    let away = |station: &AloftStation| station.at.distance_nm(FIELD);
    let nearest = stations
        .into_iter()
        .min_by(|a, b| away(a).total_cmp(&away(b)))
        .unwrap();
    assert!(away(&nearest) < 40.0);
    nearest
}

fn altitudes(station: &AloftStation) -> Vec<f64> {
    station.levels.iter().map(|l| l.altitude_ft).collect()
}

#[test]
fn the_winds_and_temperatures_aloft_are_those_at_each_altitude() {
    let mut bench = Bench::new(layered);
    let station = aloft_near(&mut bench);
    let offered: Vec<f64> = (0..=14_u32).map(|step| f64::from(step * 3_000)).collect();
    assert_eq!(altitudes(&station), offered);
    let ground_ft = bench.world.terrain_ft(station.at).unwrap();
    for level in &station.levels {
        // At the surface it is the air at the mast of a weather station.
        let feet = if level.altitude_ft == 0.0 {
            ground_ft + MAST_FT
        } else {
            level.altitude_ft
        };
        assert_eq!(level.from_deg, 90.0);
        assert!((level.speed_kt - feet / 1_000.0).abs() < 1e-6, "{level:?}");
        let celsius = 15.0 - feet / 500.0;
        assert!((level.temperature_c - celsius).abs() < 1e-6, "{level:?}");
    }
}

#[test]
fn no_wind_is_told_of_inside_a_mountain_nor_over_ground_of_unknown_height() {
    let mut high = Bench::new(layered);
    high.world.relief = Some(|_| 7_000.0);
    let lowest = altitudes(&aloft_near(&mut high));
    assert_eq!(lowest[..3], [0.0, 9_000.0, 12_000.0]);
    let mut unknown = Bench::new(layered);
    unknown.world.uncharted = vec![(FIELD, 500.0)];
    let lowest = altitudes(&aloft_near(&mut unknown));
    assert_eq!(lowest[..2], [3_000.0, 6_000.0]);
}

#[test]
fn the_tops_of_the_clouds_are_those_that_the_simulator_tells_of() {
    let mut bench = Bench::new(|place| {
        // Nothing is known to the west, and the sky to the south is clear.
        if place.at.lon_deg < FIELD.lon_deg - 0.3 {
            return unknown(place);
        }
        let mut answer = windy(place)?;
        answer.cloud_top_ft = (place.at.lat_deg > FIELD.lat_deg).then_some(9_200.0);
        Some(answer)
    });
    let tops = bench.on(60.0).weather.unwrap().cloud_tops.unwrap();
    let seen = [(0.5, 0.0), (-0.5, 0.0), (0.0, -0.7), (0.0, 3.0)].map(|(north, east)| {
        let at = LatLon::new(FIELD.lat_deg + north, FIELD.lon_deg + east);
        tops.at(at)
    });
    let nine_thousand = (9_000.0 / Weather::TOPS_STEP_FT) as u8;
    let not_covered = Some(WeatherGrid::NOT_COVERED);
    assert_eq!(seen, [Some(nine_thousand), Some(0), not_covered, None]);
}

#[test]
fn each_product_is_sent_as_often_as_the_ground_stations_do() {
    let mut bench = Bench::new(windy);
    let age = |sensed: &Sensed, product| {
        let weather = sensed.weather.as_ref().unwrap();
        weather.age_min(product).unwrap()
    };
    bench.on(60.0);
    let before = bench.on(530.0);
    assert!(age(&before, WeatherProduct::Aloft) > 9.0);
    let after = bench.on(70.0);
    assert!(age(&after, WeatherProduct::Aloft) < 1.5);
    assert!(age(&after, WeatherProduct::CloudTops) > 9.0);
    assert!(age(&bench.on(300.0), WeatherProduct::CloudTops) < 1.5);
}
