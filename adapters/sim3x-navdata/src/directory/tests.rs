use sim3x_avionics::navdata::{AirportService, NavDb};

use super::Directory;
use crate::database::Sim3xNavDb;
use crate::error::NavDataError;
use crate::fixtures::airport_directory;
use crate::parts::Parts;

const ENTRY: &str = r#"{"name":"TEST MUNI","services":["restaurant","courtesy_car"],
"facts":[["Facility Hours","24"],["Runways","09-27 6076 x 100, asphalt\n18-36 2000 x 60, turf"]]}"#;

/// A directory with one entry.
fn directory(ident: &str, entry: &str) -> Vec<u8> {
    airport_directory(&[(ident, entry)], None)
}

fn over(directory: Option<Vec<u8>>) -> Sim3xNavDb {
    Sim3xNavDb::from_parts_that_read(Parts {
        airport_directory: directory,
        ..Parts::default()
    })
}

#[test]
fn an_airport_is_looked_up_with_its_services_and_facts() {
    let db = over(Some(directory("KILG", ENTRY)));
    assert!(db.has_directory());
    let entry = db.directory("kilg").unwrap();
    assert_eq!(entry.name, "TEST MUNI");
    let expected = [AirportService::Restaurant, AirportService::CourtesyCar];
    assert_eq!(entry.services, expected);
    assert_eq!(entry.facts[1].1.lines().count(), 2);
    assert_eq!(db.directory("KXXX"), None);
    let editions = db.editions();
    let edition = editions.iter().find(|e| e.coverage == "Airport Directory");
    let edition = edition.unwrap();
    assert_eq!(edition.effective, "26-NOV-2026");
    assert_eq!(edition.expires, "24-DEC-2026", "with its cycle");
}

#[test]
fn without_a_file_there_is_no_directory() {
    let db = over(None);
    assert!(!db.has_directory() && db.directory("KILG").is_none());
}

#[test]
fn a_damaged_directory_is_refused_and_a_damaged_entry_left_out() {
    let whole = directory("KILG", ENTRY);
    for damaged in [
        &whole[1..],
        &whole[..10],
        &whole[..40],
        &whole[..whole.len() - 1],
    ] {
        let refused = Directory::read(damaged.to_vec());
        let refused = refused.map(|_| "read");
        assert!(matches!(
            refused,
            Err(NavDataError::AirportDirectory { .. })
        ));
    }
    let read = Directory::read(directory("KILG", "{}")).unwrap();
    assert_eq!(read.entry("KILG"), None);
}

#[test]
fn tables_that_cannot_be_read_damage_the_whole_file() {
    let wrong = airport_directory(&[("KILG", ENTRY)], Some(r#"{"places":[]}"#));
    let refused = Directory::read(wrong).map(|_| "read");
    let Err(NavDataError::AirportDirectory { detail }) = refused else {
        panic!("tables without stations");
    };
    assert!(detail.contains("stations"), "{detail}");
}

/// The directories are listed in `SIM3X_NAVDATA_DIRS`, separated as in `PATH`.
#[test]
#[ignore = "needs a compiled directory of airports; see SIM3X_NAVDATA_DIRS"]
fn every_entry_of_a_real_directory_can_be_read() {
    let list = std::env::var_os("SIM3X_NAVDATA_DIRS").expect("the directories to look in");
    let directories: Vec<_> = std::env::split_paths(&list).collect();
    let bytes = Parts::find(&directories).airport_directory;
    let read = Directory::read(bytes.expect("the file is there")).unwrap();
    assert!(read.entries.len() > 5_000);
    for ident in read.entries.keys() {
        let entry = read.entry(ident).unwrap();
        assert!(!entry.name.is_empty() && !entry.facts.is_empty(), "{ident}");
    }
    let wilmington = read.entry("KILG").unwrap();
    let tower = &wilmington.facts[0];
    assert_eq!(tower.0, "Control Tower Hours");
    let field = read.entry("33N").unwrap();
    assert_eq!(field.services, [AirportService::SelfServeFuel]);
}
