// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (C) 2026 Fang Luo
//! The heights as a host sees them come, from a server that is a function.

use std::collections::HashSet;
use std::path::Path;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use avionics_base::earth::{FEET_PER_METRE, LatLon};
use image::{ExtendedColorType, ImageEncoder, codecs::png::PngEncoder};
use sim_geo::Geodetic;
use sim_scenery::{TileId, encode_terrarium, project_to_tile};
use tempfile::TempDir;

use crate::layers::{PIXELS, wanted};
use crate::worker::{MOST_HELD, Pace, Wait};
use crate::{Fetch, FetchError, Heights};

/// How long a busy computer may take.
const AT_LAST: Duration = Duration::from_secs(60);
const ALPS: LatLon = LatLon::new(46.5, 8.0);
/// Asks again at once.
const HASTY: Pace = Pace {
    tile: Wait {
        first: Duration::from_millis(1),
        most: Duration::from_millis(1),
    },
    server: Wait {
        first: Duration::from_millis(1),
        most: Duration::from_millis(1),
    },
};

/// Does not ask again while a test runs.
const PATIENT: Pace = Pace {
    tile: Wait {
        first: Duration::from_secs(3_600),
        most: Duration::from_secs(3_600),
    },
    server: Wait {
        first: Duration::from_secs(3_600),
        most: Duration::from_secs(3_600),
    },
};

/// A picture whose pixels stand as high as `height_m` says of column and row.
pub(crate) fn picture(height_m: impl Fn(u32, u32) -> f64) -> Vec<u8> {
    picture_of(PIXELS, height_m)
}

pub(crate) fn picture_of(side: u32, height_m: impl Fn(u32, u32) -> f64) -> Vec<u8> {
    let pixels: Vec<u8> = (0..side)
        .flat_map(|y| (0..side).map(move |x| (x, y)))
        .flat_map(|(x, y)| encode_terrarium(height_m(x, y)))
        .collect();
    let mut png = Vec::new();
    PngEncoder::new(&mut png)
        .write_image(&pixels, side, side, ExtendedColorType::Rgb8)
        .unwrap();
    png
}

/// The tile at `zoom` that `at` is on, and the pixel there.
pub(crate) fn tile_at(at: LatLon, zoom: u8) -> (TileId, [u32; 2]) {
    let place = Geodetic::from_degrees(at.lat_deg, at.lon_deg, 0.0);
    let point = project_to_tile(&place, zoom).unwrap();
    let pixel = |part: f64| (part * f64::from(PIXELS)) as u32;
    (point.tile, [pixel(point.u), pixel(point.v)])
}

type Answer = Result<Option<Vec<u8>>, FetchError>;

/// A server, and what it was asked for.
struct Server<F> {
    asked: Arc<Mutex<Vec<TileId>>>,
    answer: F,
}

impl<F: FnMut(TileId) -> Answer + Send> Fetch for Server<F> {
    fn fetch_blocking(&mut self, address: &str) -> Answer {
        let path = address
            .strip_prefix("https://s3.amazonaws.com/elevation-tiles-prod/terrarium/")
            .unwrap();
        let mut parts = path.strip_suffix(".png").unwrap().split('/');
        let mut part = || parts.next().unwrap().parse::<u32>().unwrap();
        let (zoom, x, y) = (part() as u8, part(), part());
        let tile = TileId { zoom, x, y };
        self.asked.lock().unwrap().push(tile);
        (self.answer)(tile)
    }
}

struct Bench {
    heights: Heights,
    asked: Arc<Mutex<Vec<TileId>>>,
    folder: TempDir,
}

impl Bench {
    fn new(answer: impl FnMut(TileId) -> Answer + Send + 'static) -> Self {
        Self::at_pace(Pace::DEFAULT, answer)
    }

    fn at_pace(pace: Pace, answer: impl FnMut(TileId) -> Answer + Send + 'static) -> Self {
        let folder = tempfile::tempdir().unwrap();
        let asked = Arc::new(Mutex::new(Vec::new()));
        let server = Server {
            asked: Arc::clone(&asked),
            answer,
        };
        let fetch: Box<dyn Fetch> = Box::new(server);
        Self {
            heights: Heights::at_pace(folder.path().into(), Some(fetch), pace).unwrap(),
            asked,
            folder,
        }
    }

    fn asked(&self) -> Vec<TileId> {
        self.asked.lock().unwrap().clone()
    }

    /// Waits until all is there that is wanted at `at`.
    fn settle(&self, at: LatLon) {
        // To the place as the heights take it.
        let round = |deg: f64| (deg * 1_000.0).round() / 1_000.0;
        let at = LatLon::new(round(at.lat_deg), round(at.lon_deg));
        self.heights.look_around(at);
        let all = wanted(at);
        until(|| {
            let asked: HashSet<_> = self.asked().into_iter().collect();
            all.iter().all(|tile| asked.contains(tile))
        });
    }
}

fn until(mut is_so: impl FnMut() -> bool) {
    let began = Instant::now();
    while !is_so() {
        assert!(began.elapsed() < AT_LAST, "that never was");
        std::thread::sleep(Duration::from_millis(2));
    }
}

fn plateau(m: f64) -> Answer {
    Ok(Some(picture(|_, _| m)))
}

fn offline(folder: &Path) -> Heights {
    Heights::open(folder, None).unwrap()
}

#[test]
fn a_height_is_unknown_until_its_tile_is_there_and_then_above_the_sea() {
    let (let_go, held): (Sender<()>, Receiver<()>) = channel();
    let bench = Bench::new(move |_| {
        held.recv().ok();
        plateau(100.0)
    });
    let heights = &bench.heights;
    assert_eq!(heights.height_msl_ft(ALPS), None, "nobody said where it is");
    heights.look_around(ALPS);
    until(|| !bench.asked().is_empty());
    assert_eq!(heights.height_msl_ft(ALPS), None);
    drop(let_go);
    until(|| heights.height_msl_ft(ALPS).is_some());
    // As the tile has it: no geoid is added.
    let ft = heights.height_msl_ft(ALPS).unwrap();
    assert!((ft - 100.0 * FEET_PER_METRE).abs() < 0.01, "{ft}");
    assert!(heights.credit().contains("Mapzen / AWS terrain tiles"));
}

#[test]
fn each_tile_is_asked_for_once_and_the_nearest_first() {
    let bench = Bench::new(|_| plateau(1.0));
    bench.settle(ALPS);
    let there = ALPS.moved(90.0, 12.0);
    bench.settle(there);
    bench.settle(ALPS);
    let asked = bench.asked();
    assert_eq!(asked.first(), Some(&tile_at(ALPS, 11).0));
    let different: HashSet<_> = asked.iter().collect();
    assert_eq!(different.len(), asked.len());
}

#[test]
fn a_failure_leaves_the_ground_unknown_and_is_not_repeated_at_once() {
    for answer in [
        || Err(FetchError::Refused(503)),
        || Ok(Some(b"no picture".to_vec())),
    ] {
        let bench = Bench::at_pace(PATIENT, move |_| answer());
        bench.heights.look_around(ALPS);
        until(|| !bench.asked().is_empty());
        for step in 0..100 {
            // The aircraft goes on, which is no reason to ask again.
            let at = ALPS.moved(90.0, 0.1 * f64::from(step));
            bench.heights.look_around(at);
            assert_eq!(bench.heights.height_msl_ft(at), None);
            std::thread::sleep(Duration::from_millis(3));
        }
        assert_eq!(bench.asked().len(), 1);
        assert_eq!(bench.folder.path().read_dir().unwrap().count(), 0);
    }
}

#[test]
fn a_server_that_is_back_is_heard_again() {
    let mut times = 0;
    let bench = Bench::at_pace(HASTY, move |_| {
        times += 1;
        if times < 5 {
            return Err(FetchError::Refused(500));
        }
        plateau(7.0)
    });
    bench.heights.look_around(ALPS);
    until(|| bench.heights.height_msl_ft(ALPS).is_some());
}

#[test]
fn a_tile_that_the_server_does_not_have_is_not_asked_for_again() {
    let bench = Bench::at_pace(HASTY, |_| Ok(None));
    bench.settle(ALPS);
    bench.settle(ALPS.moved(0.0, 1.0));
    bench.settle(ALPS);
    let asked = bench.asked();
    let different: HashSet<_> = asked.iter().collect();
    assert_eq!(different.len(), asked.len());
    assert_eq!(bench.heights.height_msl_ft(ALPS), None);
}

#[test]
fn a_coarse_tile_does_not_speak_for_the_ground_near_the_aircraft() {
    let bench = Bench::new(|tile| match tile.zoom {
        11 => Ok(None),
        _ => plateau(300.0),
    });
    let far = ALPS.moved(200.0, 30.0);
    bench.heights.look_around(ALPS);
    until(|| bench.heights.height_msl_ft(far).is_some());
    for nm in [0.0, 5.0, 9.8] {
        assert_eq!(bench.heights.height_msl_ft(ALPS.moved(200.0, nm)), None);
    }
    assert!(
        bench
            .heights
            .height_msl_ft(ALPS.moved(200.0, 10.2))
            .is_some()
    );
}

#[test]
fn the_finest_tile_at_hand_answers() {
    let bench = Bench::new(|tile| plateau(f64::from(tile.zoom)));
    bench.settle(ALPS);
    for (nm, zoom) in [(5.0, 11.0), (40.0, 9.0), (150.0, 7.0)] {
        let at = ALPS.moved(90.0, nm);
        let expected = zoom * FEET_PER_METRE;
        let height = || bench.heights.height_msl_ft(at);
        until(|| height().is_some_and(|ft| (ft - expected).abs() < 0.01));
    }
}

#[test]
fn an_aircraft_that_is_put_elsewhere_finds_the_ground_there() {
    let bench = Bench::new(|tile| {
        plateau(if tile.x >> (tile.zoom - 1) == 0 {
            20.0
        } else {
            10.0
        })
    });
    let height_m = |at| {
        bench
            .heights
            .height_msl_ft(at)
            .map(|ft| (ft / FEET_PER_METRE).round())
    };
    bench.heights.look_around(ALPS);
    until(|| height_m(ALPS) == Some(10.0));
    for at in [
        LatLon::new(39.0, -105.0),
        LatLon::new(-16.8, -179.999),
        LatLon::new(71.0, -156.0),
    ] {
        bench.heights.look_around(at);
        until(|| height_m(at) == Some(20.0));
    }
    // Across the line where the longitudes begin again.
    let line = LatLon::new(-16.8, -179.999);
    bench.settle(line);
    until(|| height_m(line.moved(270.0, 5.0)) == Some(10.0));
    bench.heights.look_around(LatLon::new(f64::NAN, 0.0));
    bench.heights.look_around(LatLon::new(91.0, 0.0));
    assert_eq!(height_m(line), Some(20.0), "that was no place");
    assert_eq!(height_m(LatLon::new(f64::NAN, 0.0)), None);
    // No tile reaches the poles.
    let pole = LatLon::new(90.0, 0.0);
    bench.heights.look_around(pole);
    assert_eq!(height_m(pole), None);
}

#[test]
fn what_was_fetched_is_known_without_the_network() {
    let bench = Bench::new(|_| plateau(50.0));
    bench.settle(ALPS);
    until(|| bench.folder.path().read_dir().unwrap().count() >= wanted(ALPS).len());
    let heights = offline(bench.folder.path());
    heights.look_around(ALPS);
    until(|| heights.height_msl_ft(ALPS).is_some());
    let elsewhere = LatLon::new(10.0, 10.0);
    heights.look_around(elsewhere);
    std::thread::sleep(Duration::from_millis(50));
    assert_eq!(heights.height_msl_ft(elsewhere), None);
}

#[test]
fn nobody_waits_for_a_request_that_is_under_way() {
    let (let_go, held): (Sender<()>, Receiver<()>) = channel();
    let mut is_first = true;
    let bench = Bench::new(move |_| {
        if !std::mem::take(&mut is_first) {
            held.recv().ok();
        }
        plateau(100.0)
    });
    bench.heights.look_around(ALPS);
    until(|| bench.heights.height_msl_ft(ALPS).is_some() && bench.asked().len() == 2);
    let mut longest = Duration::ZERO;
    let mut known = 0;
    for step in 0..20_000 {
        let began = Instant::now();
        let at = ALPS.moved(90.0, f64::from(step) * 1e-4);
        bench.heights.look_around(at);
        known += usize::from(bench.heights.height_msl_ft(at).is_some());
        longest = longest.max(began.elapsed());
    }
    assert!(known > 0);
    // The answer never came meanwhile: whoever waited for it would be waiting still.
    assert_eq!(bench.asked().len(), 2);
    assert!(
        longest < AT_LAST,
        "the longest of 20000 looks and heights took {longest:?}"
    );
    drop(let_go);
}

#[test]
fn heights_stay_known_while_tiles_come() {
    let bench = Bench::new(|_| plateau(100.0));
    bench.heights.look_around(ALPS);
    until(|| bench.heights.height_msl_ft(ALPS).is_some());
    let all = wanted(ALPS).len();
    while bench.asked().len() < all {
        assert!(bench.heights.height_msl_ft(ALPS).is_some());
    }
}

#[test]
fn a_long_way_does_not_fill_the_memory() {
    let bench = Bench::new(|_| plateau(1.0));
    for lon_deg in [-120.0, -60.0, 0.0, 60.0, 120.0] {
        let at = LatLon::new(58.6, lon_deg);
        bench.settle(at);
        until(|| bench.heights.height_msl_ft(at).is_some());
        assert!(bench.heights.held() <= MOST_HELD);
    }
    assert!(bench.asked().len() > 2 * MOST_HELD);
}

#[test]
fn the_thread_ends_with_the_heights() {
    let Bench { heights, asked, .. } = Bench::new(|_| plateau(1.0));
    heights.look_around(ALPS);
    until(|| !asked.lock().unwrap().is_empty());
    drop(heights);
    until(|| Arc::strong_count(&asked) == 1);
}

#[test]
fn each_failure_doubles_the_wait_up_to_a_limit() {
    let Pace { tile, server } = Pace::DEFAULT;
    let seconds = |wait: Wait, failures| wait.after(failures).as_secs();
    assert_eq!([1, 2, 3, 40].map(|n| seconds(server, n)), [5, 10, 20, 600]);
    assert_eq!(
        [1, 2, 3, 400].map(|n| seconds(tile, n)),
        [60, 120, 240, 3_600]
    );
}
