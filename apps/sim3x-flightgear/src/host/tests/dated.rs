//! Flights on other days than today.

use flightbag_core::AirportDatabase;

use super::*;

/// The first day of the airports, as the avionics fly with them.
fn effective(together: &Together) -> String {
    let editions = together.host.deck.database().editions();
    let airports = editions
        .into_iter()
        .find(|one| one.coverage == "Airports and Runways");
    airports.unwrap().effective
}

/// The airports of the program, from a file that says they begin with a cycle of 2040.
fn airports_of_2040() -> Vec<u8> {
    let mut records = sim_scenery::builtin_airport_database().records().to_vec();
    records.truncate(3);
    for record in &mut records {
        record.effective_ymd = [2040, 1, 5];
    }
    let airports = AirportDatabase::from_records(records);
    airports.to_pack_bytes().unwrap()
}

/// The clock of this computer has a day too, and it is right for one of these flights at
/// most.
#[test]
fn the_airports_are_those_in_force_on_the_day_of_the_flight() {
    let folder = tempfile::tempdir().unwrap();
    let data = folder.path().join("no data");
    std::fs::create_dir_all(&data).unwrap();
    std::fs::write(data.join("global_airports.bin"), airports_of_2040()).unwrap();
    let mut together = Together::in_folder(folder);
    let in_the_program = effective(&Together::new());
    for (day, wanted) in [
        ("2040-02-01", "05-JAN-2040"),
        ("2026-12-30", in_the_program.as_str()),
        ("2040-02-01", "05-JAN-2040"),
        ("2026-12-30", in_the_program.as_str()),
    ] {
        together.wait(5.0);
        together.start_flightgear();
        together.flightgear.aircraft.clock_s = 0.5;
        together.flightgear.aircraft.day = day;
        together.fly(0.2);
        assert_eq!(effective(&together), wanted, "on {day}");
        assert!(together.host.suite().sensed.gps.is_some());
    }
    // A cycle that begins while they fly is for the next flight.
    together.flightgear.aircraft.day = "2040-02-01";
    together.fly(0.2);
    assert_eq!(effective(&together), in_the_program);
}
