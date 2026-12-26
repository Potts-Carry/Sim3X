//! How the cockpit's screen keeps up: with a hand, from the knob in the simulator by the avionics
//! beside it to the picture back in the simulator, and with a flight.

use std::io::Write;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Sender, channel};
use std::thread::JoinHandle;

use sim3x_avionics::command::{Command, Select};
use sim3x_avionics::demo::{Flier, STEP_S};
use sim3x_panel::{CrewAction, PanelLink};

use super::*;

/// The time between two frames of the simulator.
const SIMULATOR: Duration = Duration::from_micros(16_667);
/// The screen is quiet when nothing has changed on it for this long.
const QUIET: Duration = Duration::from_millis(120);
/// The maps are there when nothing has changed for this long.
const LOADED: Duration = Duration::from_secs(4);
/// The key on the page the panel starts with.
const GO_ON: [f32; 2] = [512.0, 597.0];
const HANDS: usize = 100;
const PICTURES: usize = 300;

#[derive(Clone, Default)]
struct Orders {
    stop: Arc<AtomicBool>,
    /// The aircraft flies, and its selected heading turns with each frame of the simulator.
    fly: Arc<AtomicBool>,
}

/// Avionics beside a simulator.
fn avionics(orders: &Orders, tell: &Sender<SocketAddr>) {
    let mut flier = Flier::at(262.0, 24.0, 70.0);
    flier.fly(20.0);
    let mut link = PanelLink::listen(NOWHERE.parse().unwrap(), "Test", &[]).unwrap();
    tell.send(link.address()).unwrap();
    let mut frame = Instant::now();
    let mut owed = Duration::ZERO;
    let stood = flier.at;
    while !orders.stop.load(Ordering::Relaxed) {
        frame += SIMULATOR;
        std::thread::sleep(frame.saturating_duration_since(Instant::now()));
        let mut asked = Vec::new();
        link.hear(|action| asked.push(action));
        if orders.fly.load(Ordering::Relaxed) {
            // It flies in steps longer than a frame, and less than one is none.
            owed += SIMULATOR;
            if let Some(rest) = owed.checked_sub(Duration::from_secs_f64(STEP_S)) {
                flier.fly(STEP_S);
                owed = rest;
            }
            asked.push(CrewAction::Command(Command::Select(Select::TurnHeading(1))));
        }
        for action in asked {
            if let CrewAction::Command(command) = action {
                flier.suite.command(command, &flier.world).unwrap();
            }
        }
        link.show(&flier.suite, &flier.world);
    }
    assert!(flier.at != stood, "it never flew");
}

/// The panel's program for the avionics at `simulator`.
fn panel(orders: &Orders, simulator: SocketAddr, tell: &Sender<SocketAddr>) {
    let folder = tempfile::tempdir().unwrap();
    std::fs::write(folder.path().join("simulator.txt"), simulator.to_string()).unwrap();
    let session = Session::begin(folder.path().to_owned(), 0, Arguments::default());
    let tiles = folder.path().join("tiles");
    let sound = Sound::new(Stand::Cockpit, folder.path());
    let mut unit = Unit::new(NOWHERE.parse().unwrap(), (session, sound), tiles).unwrap();
    tell.send(unit.server.address()).unwrap();
    while !orders.stop.load(Ordering::Relaxed) {
        unit.go_on_blocking().unwrap();
    }
}

fn begin(orders: &Orders) -> (Screen, [JoinHandle<()>; 2]) {
    let (tell, told) = channel();
    let theirs = orders.clone();
    let beside = std::thread::spawn(move || avionics(&theirs, &tell));
    let simulator = told.recv().unwrap();
    let (tell, told) = channel();
    let theirs = orders.clone();
    let panel = std::thread::spawn(move || panel(&theirs, simulator, &tell));
    let screen = Screen::open(told.recv().unwrap(), SIZE).unwrap();
    (screen, [panel, beside])
}

/// Waits for the next picture.
fn next(screen: &Screen) {
    let began = Instant::now();
    loop {
        if let Glass::New(picture) = screen.look() {
            return screen.give_back(picture);
        }
        assert!(began.elapsed() < Duration::from_secs(30), "no picture");
        std::thread::sleep(Duration::from_micros(200));
    }
}

/// Waits until nothing new has come for as long as `quiet`.
fn settle(screen: &Screen, quiet: Duration) {
    let mut changed = Instant::now();
    while changed.elapsed() < quiet {
        if let Glass::New(picture) = screen.look() {
            screen.give_back(picture);
            changed = Instant::now();
        }
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// The time each hand waits for its picture.
fn hands(screen: &Screen) -> Vec<Duration> {
    let hand = |hand: usize| {
        settle(screen, QUIET);
        // At another place between the ticks of everybody's clock each time.
        std::thread::sleep(Duration::from_micros((hand as u64 * 7_919) % 33_000));
        let began = Instant::now();
        screen.say(Said::Control(Control::Heading, Worked::Turned(1)));
        next(screen);
        began.elapsed()
    };
    (0..HANDS).map(hand).collect()
}

/// The time from each picture of a flight to the next.
fn flight(screen: &Screen) -> Vec<Duration> {
    next(screen);
    let mut before = Instant::now();
    let picture = |_| {
        next(screen);
        std::mem::replace(&mut before, Instant::now()).elapsed()
    };
    (0..PICTURES).map(picture).collect()
}

fn report(what: &str, mut took: Vec<Duration>) {
    took.sort_unstable();
    let [few, half, most, all] = [0.05, 0.5, 0.95, 1.0].map(|share| {
        let at = (took.len() - 1) as f64 * share;
        took[at as usize].as_secs_f64() * 1_000.0
    });
    writeln!(
        std::io::stdout(),
        "{what}: median {half:.1} ms, 90 of 100 in {few:.1} to {most:.1}, longest {all:.1}"
    )
    .ok();
}

#[test]
#[ignore = "measures for half a minute, and says something only on a quiet computer"]
fn the_screen_keeps_up() {
    let orders = Orders::default();
    let (screen, others) = begin(&orders);
    next(&screen);
    settle(&screen, QUIET);
    for phase in [Phase::Down, Phase::Up] {
        screen.say(Said::Touch { phase, at: GO_ON });
    }
    settle(&screen, LOADED);
    report("from a hand to its picture", hands(&screen));
    orders.fly.store(true, Ordering::Relaxed);
    report("from picture to picture in flight", flight(&screen));
    orders.stop.store(true, Ordering::Relaxed);
    for other in others {
        other.join().unwrap();
    }
}
