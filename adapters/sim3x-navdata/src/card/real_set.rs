//! The databases of a whole cycle, which are too large to keep with the sources. The first of
//! the directories in `SIM3X_NAVDATA_DIRS`, separated as in `PATH`, has the set; the others are
//! those a host looks in besides.

use super::*;
use crate::Sim3xNavDb;
use crate::parts::Parts;
use sim3x_avionics::navdata::NavDb;

const DAY_S: i64 = 86_400;

/// The coverage of what is out of date at `utc_s`, on a computer started then.
fn expired(directories: &[PathBuf], utc_s: i64) -> Vec<String> {
    let parts = Parts::find_on(directories, utc_s);
    let editions = Sim3xNavDb::from_parts_that_read(parts).editions();
    let late = editions.iter().filter(|one| one.expired(utc_s as f64));
    late.map(|one| one.coverage.clone()).collect()
}

#[test]
#[ignore = "needs a cycle of compiled navigation data; see SIM3X_NAVDATA_DIRS"]
fn a_real_set_is_whole_and_good_through_its_cycle() {
    let list = std::env::var_os("SIM3X_NAVDATA_DIRS").expect("the directories to look in");
    let directories: Vec<PathBuf> = std::env::split_paths(&list).collect();
    let set = &directories[0];
    let (mut names, mut cycles) = (Vec::new(), Vec::new());
    for offered in DatabaseFile::offered_blocking(set, &[]) {
        let database = DatabaseFile::called(&offered.file).expect("a database");
        let edition = database.check_blocking(set).expect("it is whole");
        // What follows no cycle is good for days of its own.
        if !edition.cycle.is_empty() {
            cycles.extend(edition.effective_utc_s.zip(edition.expires_utc_s));
            names.push(edition.coverage);
        }
    }
    assert_eq!(cycles.len(), 8, "with the airports: {names:?}");
    let [begins, ends] = [cycles[0].0, cycles[0].1];
    // Some files are of a day about the first one of the cycle they are made for.
    assert!(cycles.iter().all(|cycle| cycle.1 == ends), "{cycles:?}");
    // The text of the service levels is taken along with the procedures.
    let procedures = DatabaseFile::called(parts::PROCEDURES).expect("a database");
    let files = procedures.files_blocking(set).into_iter();
    assert!(
        files
            .map(|(_, name)| name)
            .any(|name| name == parts::SERVICE_LEVELS)
    );

    let drawn = parts::DRAWN.map(|(called, _)| called);
    for utc_s in [begins + 3 * 3_600, ends - DAY_S] {
        let late = expired(&directories, utc_s);
        assert!(
            late.iter().all(|one| drawn.contains(&one.as_str())),
            "{late:?}"
        );
    }
    let late = expired(&directories, ends + DAY_S);
    assert!(names.iter().all(|name| late.contains(name)), "{late:?}");
    // Before it begins, the airports of the program are the ones in force.
    let before = Parts::find_on(&directories, begins - 1).airports;
    assert!(Arc::ptr_eq(&before, &Parts::default().airports));
}
