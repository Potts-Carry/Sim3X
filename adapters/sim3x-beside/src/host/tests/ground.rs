//! The ground around an aircraft whose simulator does not tell of it.

use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Mutex, PoisonError};

use image::{ExtendedColorType, ImageEncoder, codecs::png::PngEncoder};
use sim_glass_heights::{Fetch, FetchError};
use sim3x_avionics::earth::FEET_PER_METRE;

use super::*;

/// How high the country lies, metres, and the hill that stands across the track.
const COUNTRY_M: f64 = 100.0;
const HILL_M: f64 = 1_500.0;
const SIDE: u32 = 256;

type Answer = Result<Option<Vec<u8>>, FetchError>;

/// A server for the country with a hill from `hill_deg` east on.
struct Country {
    hill_deg: f64,
    /// Every request waits here, until whoever has the other end lets go of it.
    held: Option<Receiver<()>>,
    asked: Arc<Mutex<u32>>,
}

impl Fetch for Country {
    fn fetch_blocking(&mut self, address: &str) -> Answer {
        *self.asked.lock().unwrap() += 1;
        if let Some(held) = &self.held {
            held.recv().ok();
        }
        let mut parts = address.rsplit('/').skip(1);
        let mut part = || parts.next().unwrap().parse::<u32>().unwrap();
        let (column, zoom) = (part(), part());
        let row: Vec<u8> = (0..SIDE)
            .flat_map(|x| {
                let along = f64::from(column) + (f64::from(x) + 0.5) / f64::from(SIDE);
                let lon_deg = along / f64::from(zoom).exp2() * 360.0 - 180.0;
                let is_hill = lon_deg >= self.hill_deg;
                let ground_m = if is_hill { HILL_M } else { COUNTRY_M };
                // Whole metres, by the format's two larger digits.
                let m = 32_768 + ground_m as u16;
                let [high, low] = m.to_be_bytes();
                [high, low, 0]
            })
            .collect();
        let mut png = Vec::new();
        PngEncoder::new(&mut png)
            .write_image(
                &row.repeat(SIDE as usize),
                SIDE,
                SIDE,
                ExtendedColorType::Rgb8,
            )
            .unwrap();
        Ok(Some(png))
    }
}

/// A server that cannot be reached.
struct Nobody(Arc<Mutex<u32>>);

impl Fetch for Nobody {
    fn fetch_blocking(&mut self, _: &str) -> Answer {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) += 1;
        Err(FetchError::Refused(503))
    }
}

impl Bench {
    fn at_now(&self) -> LatLon {
        self.sensed.gps.as_ref().unwrap().at
    }

    /// Over the country, with a hill so many miles ahead.
    fn before_hill(nm: f64, held: Option<Receiver<()>>) -> (Self, Arc<Mutex<u32>>) {
        let at = Flier::at(270.0, 20.0, 90.0).at;
        let asked = Arc::new(Mutex::new(0));
        let country = Country {
            hill_deg: at.moved(90.0, nm).lon_deg,
            held,
            asked: Arc::clone(&asked),
        };
        (Self::over(Some(Box::new(country))), asked)
    }

    fn ground_ft(&self, nm: f64) -> Option<f64> {
        let there = self.at_now().moved(90.0, nm);
        self.host.database().terrain_ft(there)
    }

    /// Whether the panel would not say `TAWS N/A`.
    fn is_watched(&self) -> bool {
        self.ground_ft(0.0).is_some() && !self.host.suite().hazards.uncharted_ahead
    }

    /// Flies until the avionics look ahead over ground that they know.
    fn fly_until_watched(&mut self) {
        let began = Instant::now();
        while (0..=6).any(|nm| self.ground_ft(f64::from(nm)).is_none()) {
            assert!(began.elapsed() < AT_LAST, "the ground was never known");
            self.fly(FRAME.as_secs_f64());
            std::thread::sleep(Duration::from_millis(2));
        }
        // They look once a second.
        self.fly(2.0);
        assert!(self.is_watched());
    }
}

#[test]
fn without_heights_nothing_watches_the_ground() {
    let mut bench = Bench::over(None);
    bench.fly(3.0);
    assert!(!bench.is_watched());
    assert!(bench.host.suite().hazards.uncharted_ahead);
    let asked = Arc::new(Mutex::new(0));
    let mut bench = Bench::over(Some(Box::new(Nobody(Arc::clone(&asked)))));
    let began = Instant::now();
    while *asked.lock().unwrap() == 0 {
        assert!(began.elapsed() < AT_LAST, "nobody asked");
        bench.fly(FRAME.as_secs_f64());
    }
    bench.fly(3.0);
    assert!(!bench.is_watched() && bench.host.suite().hazards.terrain.is_none());
    assert_eq!(bench.host.suite().flight.above_ground_ft, None);
}

#[test]
fn the_avionics_know_the_ground_and_warn_of_a_hill() {
    let (mut bench, _) = Bench::before_hill(1.0, None);
    bench.fly_until_watched();
    let suite = bench.host.suite();
    let above_ft = suite.flight.above_ground_ft.unwrap();
    let altitude_ft = bench.sensed.gps.as_ref().unwrap().altitude_ft.unwrap();
    let expected_ft = altitude_ft - COUNTRY_M * FEET_PER_METRE;
    assert!((above_ft - expected_ft).abs() < 1.0, "{above_ft} ft");
    let alert = suite.hazards.terrain.expect("there is a hill ahead");
    let met = alert.at.expect("it stands somewhere");
    let nm = bench.at_now().distance_nm(met);
    assert!((0.9..1.2).contains(&nm), "{nm} nm");
}

#[test]
fn level_country_is_no_reason_for_an_alert() {
    let (mut bench, _) = Bench::before_hill(100.0, None);
    bench.fly_until_watched();
    assert_eq!(bench.host.suite().hazards.terrain, None);
}

#[test]
fn a_unit_that_starts_again_knows_the_ground_at_once() {
    let (mut bench, _) = Bench::before_hill(1.0, None);
    bench.fly_until_watched();
    bench.host.restart_blocking();
    assert!(bench.ground_ft(0.0).is_some() && bench.ground_ft(5.0).is_some());
    bench.fly(3.0);
    assert!(bench.is_watched());
    assert!(bench.host.suite().hazards.terrain.is_some());
}

#[test]
fn a_display_elsewhere_is_sent_the_ground() {
    let (mut bench, _) = Bench::before_hill(4.0, None);
    bench.fly_until_watched();
    let address = bench.host.panel_address();
    let station =
        Station::<Received, CrewAction>::connect_blocking(address, PROTOCOL, AT_LAST).unwrap();
    let at = bench.at_now();
    let began = Instant::now();
    let heights = loop {
        assert!(began.elapsed() < AT_LAST, "the ground was never sent");
        bench.fly(FRAME.as_secs_f64());
        let Some(received) = station.latest_blocking(Duration::from_millis(20)) else {
            continue;
        };
        let height = |nm| received.ground.height_ft(at.moved(90.0, nm));
        if let (Some(here), Some(there)) = (height(0.0), height(6.0)) {
            break [here, there];
        }
    };
    let expected = [COUNTRY_M, HILL_M].map(|m| (m * FEET_PER_METRE).round());
    assert_eq!(heights, expected);
}

#[test]
fn no_step_waits_for_the_network() {
    let (let_go, held): (Sender<()>, Receiver<()>) = channel();
    let (mut bench, asked) = Bench::before_hill(1.0, Some(held));
    let began = Instant::now();
    while *asked.lock().unwrap() == 0 {
        assert!(began.elapsed() < AT_LAST, "nothing was asked for");
        bench.fly(FRAME.as_secs_f64());
    }
    let mut longest = Duration::ZERO;
    for _ in 0..500 {
        let began = Instant::now();
        bench.fly(FRAME.as_secs_f64());
        longest = longest.max(began.elapsed());
    }
    // The first answer has not come yet: a step that waited for it would be waiting still.
    assert_eq!(*asked.lock().unwrap(), 1);
    assert!(!bench.is_watched());
    assert!(
        longest < AT_LAST,
        "the longest of 500 steps while fetching took {longest:?}"
    );
    drop(let_go);
    bench.fly_until_watched();
}
