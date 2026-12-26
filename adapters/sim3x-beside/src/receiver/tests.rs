use sim3x_avionics::demo::{FIELD, World};
use sim3x_avionics::sensed::GpsFix;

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
    })
}

fn unknown(place: Place) -> Option<Answer> {
    Some(Answer {
        place,
        reading: None,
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
    assert_eq!(bench.asked.len(), stations.len());
    assert!((4.5..5.0).contains(&age_min(&bench.on(285.0))));
    assert_eq!(bench.asked.len(), stations.len());
    assert!(age_min(&bench.on(15.0)) < 0.5);
    assert_eq!(bench.asked.len(), 2 * stations.len());
}

#[test]
fn without_the_simulators_air_there_is_neither_weather_nor_a_station() {
    type Tells = fn(Place) -> Option<Answer>;
    let simulators: [(Tells, usize); 2] = [(silent, 12), (unknown, 24)];
    for (tells, most) in simulators {
        let mut bench = Bench::new(tells);
        let sensed = bench.on(60.0);
        assert_eq!(sensed.weather, None);
        assert_eq!(sensed.data_link, Sensed::default().data_link);
        // A simulator that says nothing is not asked again and again.
        assert!((1..=most).contains(&bench.asked.len()), "{:?}", bench.asked);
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
    assert!(!sensed.data_link.uplink && sensed.data_link.stations.is_empty());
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
