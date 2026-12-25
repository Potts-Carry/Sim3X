//! Avionics in flight, and a device beside them.

use std::net::Ipv4Addr;

use sim_glass_link::Station;
use sim3x_avionics::command::{Command, Select};
use sim3x_avionics::demo::Flier;

use super::*;
use crate::Received;

const PATIENCE: Duration = Duration::from_secs(20);

struct Beside {
    flier: Flier,
    link: PanelLink,
    station: Station<Received, CrewAction>,
    held: Yoke,
}

impl Beside {
    fn new(files: &[PathBuf]) -> Self {
        let own = SocketAddr::new(Ipv4Addr::LOCALHOST.into(), 0);
        let link = PanelLink::listen(own, "Test", files).unwrap();
        let station = Station::connect_blocking(link.address(), PROTOCOL, PATIENCE).unwrap();
        Self {
            flier: Flier::at(262.0, 24.0, 70.0),
            link,
            station,
            held: Yoke::default(),
        }
    }

    /// Does the next thing a device says, or notes that it came or went.
    fn next(&mut self) {
        let heard = self.link.host.next_blocking(PATIENCE).unwrap();
        if let Some(action) = asked(&mut self.link.holding, heard) {
            work(&mut self.flier, &mut self.held, action);
        }
    }

    /// Flies until the device shows avionics that are `as_wanted`.
    fn until(&mut self, as_wanted: impl Fn(&Received) -> bool) -> Received {
        let began = Instant::now();
        while began.elapsed() < PATIENCE {
            self.flier.fly(0.05);
            let (flier, held) = (&mut self.flier, &mut self.held);
            self.link.hear(|action| work(flier, held, action));
            self.link.show(&self.flier.suite, &self.flier.world);
            let shown = self.station.latest_blocking(PERIOD);
            if let Some(shown) = shown.filter(&as_wanted) {
                return shown;
            }
            assert!(self.station.ended().is_none());
        }
        panic!("the device never showed that");
    }
}

fn work(flier: &mut Flier, held: &mut Yoke, action: CrewAction) {
    match action {
        CrewAction::Command(command) => flier.suite.command(command, &flier.world).unwrap(),
        CrewAction::Hold(yoke) => *held = yoke,
        CrewAction::Picture(_) => panic!("the link keeps those to itself"),
    }
}

#[test]
fn it_shows_the_avionics_and_its_crew_works_them() {
    let mut beside = Beside::new(&[]);
    let shown = beside.until(|shown| shown.suite.sensed.gps.is_some());
    assert_eq!(shown.suite.aircraft.registration, "N12345");
    let before = shown.suite.selections.heading_deg;
    let turn = Command::Select(Select::TurnHeading(10));
    beside.station.send(&CrewAction::Command(turn)).unwrap();
    let after = beside.until(|shown| shown.suite.selections.heading_deg != before);
    let heading = after.suite.selections.heading_deg;
    assert!(((heading - before).rem_euclid(360.0) - 10.0).abs() < 1e-6);
    assert_eq!(beside.flier.suite.selections.heading_deg, heading);
}

#[test]
fn it_shows_the_ground_the_database_knows() {
    let mut beside = Beside::new(&[]);
    let here = beside.flier.at;
    let ground = beside.flier.world.terrain_ft(here).unwrap();
    let shown = beside.until(|shown| shown.ground.height_ft(here).is_some());
    assert_eq!(shown.ground.height_ft(here), Some(ground.round()));
}

#[test]
fn a_disconnect_button_held_there_is_let_go_of_when_it_leaves() {
    let mut beside = Beside::new(&[]);
    let held = Yoke {
        disconnect: true,
        trim: 0,
    };
    beside.station.send(&CrewAction::Hold(held)).unwrap();
    beside.next();
    beside.next();
    assert_eq!(beside.held, held, "it came, and its crew held the button");
    let Beside {
        mut link,
        station,
        mut held,
        mut flier,
    } = beside;
    drop(station);
    let left = link.host.next_blocking(PATIENCE).unwrap();
    let action = asked(&mut link.holding, left).unwrap();
    work(&mut flier, &mut held, action);
    assert_eq!(held, Yoke::default());
}

#[test]
fn a_device_that_held_nothing_leaves_the_yoke_to_the_one_that_does() {
    let mut beside = Beside::new(&[]);
    let held = Yoke {
        disconnect: false,
        trim: 1,
    };
    beside.station.send(&CrewAction::Hold(held)).unwrap();
    beside.next();
    beside.next();
    let address = beside.link.address();
    let other: Station<Received, CrewAction> =
        Station::connect_blocking(address, PROTOCOL, PATIENCE).unwrap();
    beside.next();
    drop(other);
    beside.next();
    assert_eq!(beside.held, held);
}

#[test]
fn a_device_gets_the_files_it_is_offered() {
    let (from, to) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let pack = from.path().join("nasr_waypoints.bin");
    std::fs::write(&pack, b"a pack").unwrap();
    let mut beside = Beside::new(&[pack]);
    let wanted = vec!["nasr_waypoints.bin".to_owned()];
    beside.station.fetch(to.path().to_owned(), wanted).unwrap();
    let station = &beside.station;
    let there = |_: &Received| to.path().join("nasr_waypoints.bin").is_file();
    assert!(station.ended().is_none());
    beside.until(there);
    let copied = std::fs::read(to.path().join("nasr_waypoints.bin")).unwrap();
    assert_eq!(copied, b"a pack");
}

/// Whoever turns a knob waits for the answer, which must not wait for the next state's time.
#[test]
fn what_a_crew_does_is_answered_at_once() {
    let mut beside = Beside::new(&[]);
    beside.next();
    beside.link.show(&beside.flier.suite, &beside.flier.world);
    let before = beside.station.latest_blocking(PATIENCE).unwrap();
    // As if the time between two states were far from over.
    beside.link.shown = Some(Instant::now() + PATIENCE);
    beside.link.near.shown(Instant::now() + PATIENCE);
    beside.link.show(&beside.flier.suite, &beside.flier.world);
    let turn = Command::Select(Select::TurnHeading(10));
    beside.station.send(&CrewAction::Command(turn)).unwrap();
    let began = Instant::now();
    let mut worked = false;
    while !worked {
        assert!(began.elapsed() < PATIENCE, "nothing was heard");
        let (flier, held) = (&mut beside.flier, &mut beside.held);
        beside.link.hear(|action| {
            work(flier, held, action);
            worked = true;
        });
    }
    beside.link.show(&beside.flier.suite, &beside.flier.world);
    let after = beside.station.latest_blocking(PATIENCE).unwrap();
    let heading = |shown: &Received| shown.suite.selections.heading_deg;
    assert_ne!(heading(&after), heading(&before));
}

#[test]
fn every_second_frame_of_sixty_is_shown_also_when_it_is_early() {
    let mut beside = Beside::new(&[]);
    beside.next();
    let frame = Duration::from_micros(16_667);
    let early = Duration::from_millis(3);
    for (after, sent) in [(frame, false), (frame * 2 - early, true)] {
        let before = Instant::now().checked_sub(after);
        beside.link.shown = before;
        beside.link.show(&beside.flier.suite, &beside.flier.world);
        assert_eq!(beside.link.shown != before, sent, "{after:?}");
    }
}

/// How long after the last state each one is shown, ms, with frames as far apart as `gaps` has
/// them in turn, µs, for ten seconds. The second before that is left out: the frames have to
/// be known first.
fn between_states(gaps: &[u64]) -> Vec<f64> {
    let began = Instant::now();
    let (mut frames, mut at, mut shown) = (Frames::default(), began, None);
    let mut states = Vec::new();
    for gap in gaps.iter().cycle() {
        frames.came(at);
        if is_due(shown, at) {
            shown = Some(following(shown, at, frames.are_slow()));
            states.push(at);
        }
        at += Duration::from_micros(*gap);
        if at > began + Duration::from_secs(11) {
            break;
        }
    }
    states.retain(|at| *at >= began + Duration::from_secs(1));
    let pairs = states.iter().zip(states.iter().skip(1));
    pairs
        .map(|(one, next)| (*next - *one).as_secs_f64() * 1e3)
        .collect()
}

#[test]
fn every_second_frame_of_sixty_is_shown_when_they_come_early_and_late() {
    let steady = between_states(&[16_667]);
    assert!(steady.iter().all(|ms| (ms - 33.334).abs() < 0.001));
    // Each of them up to 3 ms early or late, so that two are 27 to 40 ms apart.
    let unsteady = between_states(&[19_667, 10_667, 22_667, 13_667, 13_667, 19_667]);
    assert!((299..=300).contains(&unsteady.len()), "{}", unsteady.len());
    assert!(unsteady.iter().all(|ms| (27.0..=40.0).contains(ms)));
}

#[test]
fn forty_states_a_second_are_shown_of_frames_like_those_of_x_plane() {
    for gaps in [
        &[19_000][..],
        &[20_000],
        &[21_000],
        &[19_000, 21_000, 20_000],
    ] {
        let states = between_states(gaps);
        assert!((398..=401).contains(&states.len()), "{}", states.len());
        assert!(states.iter().all(|ms| (18.9..=42.1).contains(ms)));
    }
    // As many as there are frames.
    assert_eq!(between_states(&[40_000]).len(), 250);
}

#[test]
fn what_a_standstill_missed_is_not_made_up_for() {
    let shown = Instant::now();
    for missed in [PERIOD * 2, PATIENCE] {
        let now = shown + missed;
        assert_eq!(following(Some(shown), now, true), now);
    }
}

/// What the log has once a panel was to be shown at `address`, and whether it can be.
fn logged(address: &str) -> (String, bool) {
    let log = tempfile::NamedTempFile::new().unwrap();
    let subscriber = tracing_subscriber::fmt()
        .with_ansi(false)
        .with_writer(std::sync::Mutex::new(log.reopen().unwrap()))
        .finish();
    let address = address.parse().unwrap();
    let link =
        tracing::subscriber::with_default(subscriber, || PanelLink::listen(address, "Test", &[]));
    let log = std::fs::read_to_string(log.path()).unwrap();
    (log, link.is_ok())
}

#[test]
fn a_panel_open_to_the_network_is_warned_of_in_one_line() {
    // Kept for documentation, so no computer has it and the test opens nothing.
    let (log, open) = logged("192.0.2.1:0");
    assert!(!open);
    assert_eq!(log.lines().count(), 1, "{log}");
    for said in ["WARN", "192.0.2.1", "nothing guards", "autopilot"] {
        assert!(log.contains(said), "{log}");
    }
    assert_eq!(logged("127.0.0.1:0"), (String::new(), true));
}

#[test]
fn a_picture_comes_whole_and_its_device_hears_that_it_is_kept() {
    let mut beside = Beside::new(&[]);
    let picture: Vec<u8> = (0..300_000_u32).map(|n| (n % 251) as u8).collect();
    let sent: Vec<CrewAction> = parts(&picture).collect();
    assert_eq!(sent.len(), 5);
    for part in &sent {
        beside.station.send(part).unwrap();
    }
    let mut cards = [Vec::new(), Vec::new()];
    let began = Instant::now();
    // A card that is full takes nothing, and nobody is told that it did.
    for (card, takes) in cards.iter_mut().zip([false, true]) {
        while card.is_empty() {
            assert!(began.elapsed() < PATIENCE, "the picture never came");
            beside.link.hear(|_| ());
            beside.link.keep_pictures(|png| {
                card.push(png.to_vec());
                takes
            });
            std::thread::yield_now();
        }
        if takes {
            beside.until(|shown| shown.pictures == 1);
        } else {
            let shown = beside.until(|shown| shown.suite.sensed.gps.is_some());
            assert_eq!(shown.pictures, 0);
            for part in &sent {
                beside.station.send(part).unwrap();
            }
        }
    }
    assert_eq!(cards, [[picture.clone()], [picture]]);
}

#[test]
fn every_device_is_told_at_once_of_a_kept_picture() {
    let mut beside = Beside::new(&[]);
    for part in parts(&[0; 9]) {
        beside.station.send(&part).unwrap();
    }
    // Nothing else is due for anybody.
    let later = Instant::now() + PATIENCE;
    beside.link.near.shown(later);
    beside.link.shown = Some(later);
    let mut kept = false;
    while !kept {
        assert!(Instant::now() < later, "the picture never came");
        assert!(!beside.link.near.is_due(Instant::now()));
        beside.link.hear(|_| ());
        beside.link.keep_pictures(|_| {
            kept = true;
            true
        });
        std::thread::yield_now();
    }
    assert!(beside.link.near.is_due(Instant::now()));
    assert_eq!(beside.link.shown, None);
}

#[test]
fn a_picture_without_end_is_not_gathered_for_ever() {
    let mut pictures = pictures::Pictures::default();
    let mut take = |goes_on| {
        let part = crate::PicturePart {
            goes_on,
            png: vec![0; 256 << 10],
        };
        assert!(
            pictures
                .take(Heard::Action(1, CrewAction::Picture(part)))
                .is_none()
        );
    };
    for _ in 0..40 {
        take(true);
    }
    take(false);
    let mut length = None;
    pictures.keep(|png| {
        length = Some(png.len());
        false
    });
    assert!(length.is_some_and(|length| length <= 8 << 20), "{length:?}");
}

/// Of X-Plane's records, 60 a second, a display on this computer is shown the one that another
/// device is not.
#[test]
fn a_display_on_this_computer_is_shown_every_frame() {
    let mut beside = Beside::new(&[]);
    beside.next();
    beside.link.show(&beside.flier.suite, &beside.flier.world);
    assert!(beside.station.latest_blocking(PATIENCE).is_some());
    // Another device was shown one just now.
    let other = Some(Instant::now() + PATIENCE);
    beside.link.shown = other;
    beside.flier.fly(0.05);
    beside.link.frame(Instant::now());
    beside.link.show(&beside.flier.suite, &beside.flier.world);
    let shown = beside.station.latest_blocking(PATIENCE).unwrap();
    assert_eq!(*shown.suite, beside.flier.suite);
    assert_eq!(beside.link.shown, other, "the other device still waits");
}
