//! Databases on the card of the unit.

use std::net::{Ipv4Addr, SocketAddr};
use std::path::Path;
use std::time::{Duration, Instant};

use flightbag_core::AirportDatabase;
use sim_avionics_bay::Ground;
use sim_glass_link::Station;
use sim3x_avionics::suite::updates::{DatabaseCommand, Standing, UpdateOutcome};
use sim3x_panel::{CrewAction, PROTOCOL, Received};
use tempfile::TempDir;

use super::disk::{in_folder, store_a_route, stored};
use super::*;

const FILE: &str = "airspace_areas.json";
const PATIENCE: Duration = Duration::from_secs(20);
const INSTALLED: Standing = Standing::Ended(UpdateOutcome::Installed);

/// A computer with the airspace areas of one cycle, and a unit with those of the next on its
/// card.
struct Desk {
    unit: TempDir,
    data: TempDir,
}

impl Desk {
    fn new() -> Self {
        let [unit, data] = [(); 2].map(|()| tempfile::tempdir().unwrap());
        let card = unit.path().join("card");
        std::fs::create_dir_all(&card).unwrap();
        for (folder, day) in [(data.path(), "2026/11/26"), (&card, "2026/12/24")] {
            let areas = format!(r#"{{"effective":"{day}","areas":[]}}"#);
            std::fs::write(folder.join(FILE), areas).unwrap();
        }
        Self { unit, data }
    }

    fn fly(&self) -> Bench {
        n642sp(Options {
            data: vec![self.data.path().to_owned()],
            link: Some(SocketAddr::new(Ipv4Addr::LOCALHOST.into(), 0)),
            ..in_folder(self.unit.path())
        })
    }
}

/// The first day of what the avionics fly with that is called `coverage`.
fn effective(bench: &Bench, coverage: &str) -> String {
    let editions = deck(bench).unwrap().database().editions();
    let mut called = editions.into_iter();
    let called = called.find(|one| one.coverage == coverage);
    called.unwrap().effective
}

/// The day of the areas the avionics fly with.
fn day(bench: &Bench) -> String {
    effective(bench, "Airspace Areas")
}

/// Flies until the panel is `as_wanted`: the card is read beside the flight.
fn patiently(bench: &mut Bench, as_wanted: impl Fn(&Suite) -> bool) {
    let began = Instant::now();
    while !as_wanted(suite(bench)) {
        assert!(began.elapsed() < PATIENCE, "it never came to that");
        fly(bench, 0.2);
    }
}

fn ask(bench: &mut Bench, command: DatabaseCommand) {
    let command = Command::Databases(command);
    deck_mut(bench).command(command).unwrap();
}

/// The unit starts again. What is wired to it does not, so that this mends nothing.
#[test]
fn a_database_from_the_card_is_flown_with_after_back_and_the_unit_keeps_its_memory() {
    let desk = Desk::new();
    let mut bench = desk.fly();
    store_a_route(&mut bench);
    assert!(
        deck_mut(&mut bench)
            .installation
            .failures
            .switch("standby", true)
    );
    patiently(&mut bench, |suite| suite.updates.waiting);
    ask(&mut bench, DatabaseCommand::UpdateAll);
    patiently(&mut bench, |suite| {
        suite.updates.standing(FILE) == INSTALLED
    });
    assert_eq!(day(&bench), "26-NOV-2026", "until it starts again");
    let uptime_s = sensed(&bench).uptime_s;

    // This is what BACK sends.
    ask(&mut bench, DatabaseCommand::Finish);
    patiently(&mut bench, |suite| {
        suite.updates.standing(FILE) == Standing::Offered
    });
    assert_eq!(day(&bench), "24-DEC-2026");
    assert_eq!(stored(&bench), 1, "the unit keeps its memory");
    fly(&mut bench, 0.2);
    assert!(sensed(&bench).standby.is_none() && sensed(&bench).gps.is_some());
    assert!(sensed(&bench).uptime_s > uptime_s);
    bench.close();
    assert_eq!(day(&desk.fly()), "24-DEC-2026", "the next run");
}

fn connected(bench: &mut Bench) -> Station<Received, CrewAction> {
    let address = panel(bench).address().unwrap();
    Station::connect_blocking(address, PROTOCOL, PATIENCE).unwrap()
}

/// The areas a device is offered.
fn fetched(station: &Station<Received, CrewAction>, folder: &Path) -> String {
    let began = Instant::now();
    station
        .fetch(folder.to_owned(), vec![FILE.to_owned()])
        .unwrap();
    while !station.fetched().complete {
        assert!(began.elapsed() < PATIENCE, "{:?}", station.fetched());
        std::thread::yield_now();
    }
    std::fs::read_to_string(folder.join(FILE)).unwrap()
}

#[test]
fn a_device_is_let_go_and_comes_back_to_what_was_installed() {
    let desk = Desk::new();
    let mut bench = desk.fly();
    bench.attend();
    let station = connected(&mut bench);
    let folder = tempfile::tempdir().unwrap();
    assert!(fetched(&station, folder.path()).contains("2026/11/26"));
    let press = |command| {
        let command = CrewAction::Command(Command::Databases(command));
        station.send(&command).unwrap();
    };
    patiently(&mut bench, |suite| suite.updates.waiting);
    press(DatabaseCommand::UpdateAll);
    patiently(&mut bench, |suite| {
        suite.updates.standing(FILE) == INSTALLED
    });
    press(DatabaseCommand::Finish);
    let began = Instant::now();
    while station.ended().is_none() {
        assert!(began.elapsed() < PATIENCE, "it was never let go");
        fly(&mut bench, 0.2);
    }
    let station = connected(&mut bench);
    let folder = tempfile::tempdir().unwrap();
    assert!(fetched(&station, folder.path()).contains("2026/12/24"));
}

/// The unit goes by the time it was told last until its receiver tells it the time. Here that
/// was on a flight in 2040.
#[test]
fn the_airports_are_those_in_force_at_the_time_the_receiver_tells() {
    const IN_2040: i64 = 2_212_000_000;
    let desk = Desk::new();
    let mut records = sim_scenery::builtin_airport_database().records().to_vec();
    records.truncate(3);
    for record in &mut records {
        record.effective_ymd = [2040, 1, 5];
    }
    let pack = AirportDatabase::from_records(records).to_pack_bytes();
    std::fs::write(desk.data.path().join("global_airports.bin"), pack.unwrap()).unwrap();
    let airports = |bench: &Bench| effective(bench, "Airports and Runways");
    let mut bench = desk.fly();
    fly(&mut bench, 0.2);
    let now = airports(&bench);
    assert_ne!(now, "05-JAN-2040");

    store_a_route(&mut bench);
    let deck = deck(&bench).unwrap();
    assert!(deck.aboard.learn_time(IN_2040, deck.database()));
    deck.aboard.read_database(&Ground::new(|_| None));
    bench.restart().unwrap();
    assert_eq!(airports(&bench), "05-JAN-2040");
    fly(&mut bench, 0.2);
    assert_eq!(airports(&bench), now);
    assert_eq!(stored(&bench), 1, "the unit keeps its memory");
}
