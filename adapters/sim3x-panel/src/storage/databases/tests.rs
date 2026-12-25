//! Installing databases, on real folders.

use std::fs;

use sim3x_avionics::command::Command;
use sim3x_avionics::demo::Flier;
use sim3x_avionics::suite::updates::{Offered, Standing};

use super::*;

const PATIENCE: Duration = Duration::from_secs(20);
const AREAS: &str = "airspace_areas.json";
const OBSTACLES: &str = "DOF.DAT";

/// A file of airspace areas of a day, `2026/12/23`.
fn areas(day: &str) -> String {
    format!(r#"{{"effective":"{day}","areas":[]}}"#)
}

/// A file of one obstacle of a day, `12/23/26`.
fn obstacles(day: &str) -> String {
    format!(
        "  CURRENCY DATE = {day}\n10-000123 O US DE {:<16} 39 45 30.00N 075 32 15.50W {:<18} \
         1 00310 00505 R 4 D M {:<14} A 2026123\n",
        "WILMINGTON", "TOWER", "1998AEA00512OE"
    )
}

/// A unit, its card and its folder of databases.
struct Unit {
    flier: Flier,
    databases: Databases,
    disk: tempfile::TempDir,
    directories: Vec<PathBuf>,
}

impl Unit {
    /// With `files` on the card and `hosts` in the folder of the host.
    fn with(files: &[(&str, &str)], hosts: &[(&str, &str)]) -> Self {
        let disk = tempfile::tempdir().unwrap();
        for (folder, files) in [("card", files), ("host", hosts)] {
            fs::create_dir(disk.path().join(folder)).unwrap();
            for (name, text) in files {
                fs::write(disk.path().join(folder).join(name), text).unwrap();
            }
        }
        let mut unit = Self {
            flier: Flier::touring(),
            databases: Databases::new(disk.path().join("card")),
            disk,
            directories: Vec::new(),
        };
        unit.start();
        unit
    }

    /// Gives it power.
    fn start(&mut self) {
        let host = self.disk.path().join("host");
        self.flier = Flier::touring();
        self.databases = Databases::new(self.disk.path().join("card"));
        self.directories = self
            .databases
            .install_in_blocking(&self.disk.path().join("own"), vec![host]);
        self.settle();
    }

    fn ask(&mut self, command: DatabaseCommand) {
        self.flier.ask(Command::Databases(command)).unwrap();
    }

    fn updates(&self) -> &Updates {
        &self.flier.suite.updates
    }

    /// Goes on until the avionics know everything and nothing is left to do.
    fn settle(&mut self) {
        self.databases.looked_again();
        loop {
            let known = self.updates().clone();
            let mut told = self.databases.step_blocking(&known);
            let working = self.databases.work.is_some();
            if told.is_none() && working {
                told = self.databases.wait_blocking(PATIENCE);
            }
            match told {
                Some(command) => self.ask(command),
                None if working => {}
                None if self.updates().wanted().is_none() => return,
                None => {}
            }
        }
    }

    /// The first file called `name` there is in the folders the unit reads.
    fn read(&self, name: &str) -> Option<String> {
        let mut paths = self.directories.iter().map(|folder| folder.join(name));
        fs::read_to_string(paths.find(|path| path.is_file())?).ok()
    }

    /// The names of the folders the unit has installed databases in.
    fn own(&self) -> Vec<String> {
        let entries = fs::read_dir(self.disk.path().join("own")).unwrap();
        let mut names: Vec<_> = entries
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort_unstable();
        names
    }
}

#[test]
fn what_is_newer_on_the_card_is_aboard_after_the_next_start() {
    let (old, new) = (areas("2026/11/26"), areas("2026/12/23"));
    let mut unit = Unit::with(
        &[(AREAS, &new), (OBSTACLES, &obstacles("12/23/26"))],
        &[(AREAS, &old)],
    );
    assert!(unit.updates().waiting, "the page is up");
    unit.ask(DatabaseCommand::UpdateAll);
    unit.settle();
    for file in [AREAS, OBSTACLES] {
        let installed = Standing::Ended(UpdateOutcome::Installed);
        assert_eq!(unit.updates().standing(file), installed, "{file}");
    }
    assert!(!unit.updates().has_newer(), "the card is compared anew");
    // The unit flies on with what it began with.
    assert_eq!(unit.read(AREAS).as_ref(), Some(&old));
    assert_eq!(unit.read(OBSTACLES), None);
    unit.ask(DatabaseCommand::Finish);
    assert!(unit.updates().restart);

    unit.start();
    assert_eq!(unit.read(AREAS), Some(new));
    assert_eq!(unit.read(OBSTACLES), Some(obstacles("12/23/26")));
    assert!(unit.updates().offered().iter().all(Offered::is_current));

    // Nothing of it hangs on the card.
    fs::remove_dir_all(unit.disk.path().join("card")).unwrap();
    unit.settle();
    assert_eq!(unit.updates().slot, DatabaseSlot::Empty);
    assert_eq!(unit.read(OBSTACLES), Some(obstacles("12/23/26")));
}

#[test]
fn a_file_that_is_cut_off_is_refused_and_the_old_one_stays() {
    let old = areas("2026/11/26");
    let whole = obstacles("12/23/26");
    let cut = &whole[..whole.len() - 9];
    let mut unit = Unit::with(&[(OBSTACLES, cut)], &[(AREAS, &old)]);
    let row = &unit.updates().offered()[0];
    assert!(row.is_newer(), "its beginning says nothing of its end");
    unit.ask(DatabaseCommand::UpdateAll);
    unit.settle();
    let refused = Standing::Ended(UpdateOutcome::Damaged);
    assert_eq!(unit.updates().standing(OBSTACLES), refused);
    assert_eq!(unit.own(), [""; 0], "nothing of it is left");
    unit.ask(DatabaseCommand::Finish);
    assert!(!unit.updates().restart, "there is nothing to start for");

    // The whole file goes in where the cut one did not.
    fs::write(unit.disk.path().join("card").join(OBSTACLES), &whole).unwrap();
    unit.settle();
    unit.ask(DatabaseCommand::Update(OBSTACLES.to_owned()));
    unit.settle();
    unit.start();
    assert_eq!(unit.read(OBSTACLES), Some(whole));
    assert_eq!(unit.read(AREAS), Some(old));
}

#[test]
fn a_damaged_file_is_shown_and_cannot_be_asked_for() {
    let mut unit = Unit::with(&[(AREAS, "{\"effective\":")], &[]);
    let row = &unit.updates().offered()[0];
    assert_eq!((row.file.as_str(), &row.on_card), (AREAS, &None));
    let refused = unit
        .flier
        .ask(Command::Databases(DatabaseCommand::UpdateAll));
    assert!(refused.is_err());
    unit.settle();
    assert_eq!(unit.own(), [""; 0]);
}

#[test]
fn the_card_that_is_pulled_out_leaves_the_unit_as_it_was() {
    let old = areas("2026/11/26");
    let mut unit = Unit::with(&[(AREAS, &areas("2026/12/23"))], &[(AREAS, &old)]);
    fs::remove_dir_all(unit.disk.path().join("card")).unwrap();
    unit.ask(DatabaseCommand::UpdateAll);
    unit.settle();
    let failed = Standing::Ended(UpdateOutcome::CardFault);
    assert_eq!(unit.updates().standing(AREAS), failed);
    assert_eq!(unit.updates().slot, DatabaseSlot::Empty);
    unit.start();
    assert_eq!(unit.read(AREAS), Some(old));
}

#[test]
fn what_was_replaced_is_removed_and_what_is_newer_elsewhere_comes_first() {
    let mut unit = Unit::with(&[(AREAS, &areas("2026/12/23"))], &[]);
    unit.ask(DatabaseCommand::UpdateAll);
    unit.settle();
    let newer = areas("2027/01/21");
    fs::write(unit.disk.path().join("card").join(AREAS), &newer).unwrap();
    unit.settle();
    unit.ask(DatabaseCommand::UpdateAll);
    unit.settle();
    assert_eq!(unit.own(), ["000001", "000002"]);
    fs::create_dir(unit.disk.path().join("own/unproven")).unwrap();
    unit.start();
    assert_eq!(unit.own(), ["000002"], "with what a lost copy left");
    assert_eq!(unit.read(AREAS), Some(newer));

    let newest = areas("2027/02/18");
    fs::write(unit.disk.path().join("host").join(AREAS), &newest).unwrap();
    unit.start();
    assert_eq!(unit.read(AREAS), Some(newest));
}

#[test]
fn a_host_that_has_no_place_for_databases_says_so() {
    let mut unit = Unit::with(&[(AREAS, &areas("2026/12/23"))], &[]);
    let own = unit.disk.path().join("file");
    fs::write(&own, "no folder").unwrap();
    let host = vec![unit.disk.path().join("host")];
    unit.flier = Flier::touring();
    unit.databases = Databases::new(unit.disk.path().join("card"));
    let directories = unit.databases.install_in_blocking(&own, host.clone());
    assert_eq!(directories, host, "it flies with those of the host");
    unit.settle();
    assert_eq!(unit.updates().slot, DatabaseSlot::Fixed);
    assert!(!unit.updates().waiting);
    let refused = unit
        .flier
        .ask(Command::Databases(DatabaseCommand::UpdateAll));
    assert!(refused.is_err());
}
