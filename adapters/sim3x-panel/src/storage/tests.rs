//! What outlives the power, and what a crew and a person with a computer put on the card.

mod pictures;

use std::path::Path;

use sim3x_avionics::Suite;
use sim3x_avionics::aircraft::c172s;
use sim3x_avionics::command::{AlertCommand, Command};
use sim3x_avionics::demo::Flier;
use sim3x_avionics::suite::fms::{
    CardCommand, CardFile, CardJob, CardOutcome, PlanCommand, StoredCommand,
};

use super::*;

/// A unit in flight, and its disk.
struct Unit {
    flier: Flier,
    storage: Storage,
}

impl Unit {
    fn on(folder: &Path) -> Self {
        Self {
            flier: Flier::touring(),
            storage: Storage::open_blocking(folder).unwrap(),
        }
    }

    /// Goes on for a few frames, looking through the card at once.
    fn go_on(&mut self) {
        self.storage.card.looked_again();
        for _ in 0..4 {
            self.flier.fly(0.05);
            if let Some(command) = self.storage.step_blocking(&self.flier.suite) {
                self.flier.send(command);
            }
        }
        assert_eq!(self.flier.suite.fms.card.job, None);
    }

    fn ask(&mut self, command: PlanCommand) {
        self.flier.ask(Command::Plan(command)).unwrap();
        self.go_on();
    }

    fn outcome(&self) -> Option<&CardOutcome> {
        self.flier.suite.fms.card.outcome.as_ref()
    }

    fn files(&self) -> Vec<String> {
        self.flier.suite.fms.card.files.clone().unwrap_or_default()
    }
}

#[test]
fn what_the_unit_knew_when_its_power_went_is_there_when_it_comes_back() {
    let folder = tempfile::tempdir().unwrap();
    let mut unit = Unit::on(folder.path());
    assert_eq!(unit.storage.memory_blocking(), None, "it is new");
    unit.ask(PlanCommand::Stored(StoredCommand::Save(None)));
    unit.flier.fly(120.0);
    let memory = unit.flier.suite.memory();
    assert_eq!(memory.logs, unit.flier.suite.logs);
    unit.storage.keep_blocking(memory.clone());
    let kept = Storage::open_blocking(folder.path())
        .unwrap()
        .memory_blocking();
    assert_eq!(kept.as_ref(), Some(&memory));
    let again = Suite::remembering(c172s("N642SP"), memory);
    assert_eq!(again.fms.stored, unit.flier.suite.fms.stored);
    assert_eq!(again.settings.map, unit.flier.suite.settings.map);
}

#[test]
fn a_memory_that_cannot_be_used_is_put_aside_and_not_lost() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("memory.json");
    std::fs::write(&file, "{\"settings\": 1}").unwrap();
    let mut unit = Unit::on(folder.path());
    assert_eq!(unit.storage.memory_blocking(), None);
    let told = |unit: &Unit| {
        let messages = unit.flier.suite.alerts.messages.iter();
        let texts = messages.map(|message| message.text.as_str());
        let lost = texts.filter(|text| text.starts_with("Data Lost - "));
        lost.count()
    };
    assert_eq!(told(&unit), 0);
    unit.go_on();
    assert_eq!(told(&unit), 1);
    // It waits until the crew has read it, and does not come again.
    unit.flier.fly(120.0);
    unit.go_on();
    assert_eq!(told(&unit), 1);
    let read = Command::Alert(AlertCommand::SeeMessages);
    unit.flier.ask(read).unwrap();
    unit.flier.fly(60.0);
    unit.go_on();
    assert_eq!(told(&unit), 0);
    let aside = folder.path().join("memory.unusable.json");
    assert_eq!(std::fs::read_to_string(aside).unwrap(), "{\"settings\": 1}");
    assert!(unit.storage.memory_blocking().is_some(), "it began another");
}

#[test]
fn a_memory_that_cannot_be_written_is_told_until_it_can_be() {
    let folder = tempfile::tempdir().unwrap();
    let mut unit = Unit::on(folder.path());
    unit.go_on();
    let told = |unit: &Unit| {
        let mut messages = unit.flier.suite.alerts.messages.iter();
        messages.any(|message| message.text == "Memory Full")
    };
    assert!(!told(&unit));
    // A folder stands where the memory is to be written.
    let in_the_way = folder.path().join("memory.new");
    std::fs::create_dir(&in_the_way).unwrap();
    unit.flier.fly(120.0);
    unit.storage.keep_blocking(unit.flier.suite.memory());
    unit.go_on();
    unit.flier.fly(1.0);
    assert!(told(&unit) && unit.flier.suite.status.memory_full);
    std::fs::remove_dir(&in_the_way).unwrap();
    unit.storage.keep_blocking(unit.flier.suite.memory());
    unit.go_on();
    assert!(!unit.flier.suite.status.memory_full);
}

#[test]
fn a_plan_goes_from_one_aircraft_to_another_on_the_card() {
    let (one, other) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let mut unit = Unit::on(one.path());
    unit.ask(PlanCommand::Stored(StoredCommand::Save(None)));
    let last = unit.flier.suite.fms.stored.len() - 1;
    unit.ask(PlanCommand::Card(CardCommand::ExportPlan(last)));
    let Some(CardOutcome::Exported(name)) = unit.outcome().cloned() else {
        panic!("{:?}", unit.outcome());
    };
    assert_eq!(unit.files(), std::slice::from_ref(&name));

    let mut second = Unit::on(other.path());
    second.go_on();
    assert_eq!(second.files(), [""; 0]);
    let [from, to] = [&one, &other].map(|folder| folder.path().join("card").join(&name));
    std::fs::copy(from, to).unwrap();
    std::fs::write(other.path().join("card/notes.txt"), "no plan").unwrap();
    second.go_on();
    assert_eq!(
        second.files(),
        std::slice::from_ref(&name),
        "and not the notes"
    );
    second.ask(PlanCommand::Card(CardCommand::Import(name)));
    assert!(matches!(
        second.outcome(),
        Some(CardOutcome::Imported { .. })
    ));
    let route = |unit: &Unit| {
        let plan = unit.flier.suite.fms.stored.last().unwrap();
        let points = plan.points().map(|point| point.ident.clone());
        points.collect::<Vec<_>>()
    };
    assert_eq!(route(&second), route(&unit));
}

#[test]
fn a_card_that_is_pulled_out_is_gone_from_the_pages() {
    let folder = tempfile::tempdir().unwrap();
    let mut unit = Unit::on(folder.path());
    unit.storage.data_log = None;
    unit.go_on();
    assert!(unit.flier.suite.fms.card.files.is_some());
    std::fs::remove_dir_all(folder.path().join("card")).unwrap();
    unit.go_on();
    assert_eq!(unit.flier.suite.fms.card.files, None);
}

#[test]
fn a_file_is_written_once_and_never_over_another() {
    let folder = tempfile::tempdir().unwrap();
    let mut storage = Storage::open_blocking(folder.path()).unwrap();
    let job = |name: &str| sim3x_avionics::suite::fms::Card {
        job: Some(CardJob::Write {
            name: name.to_owned(),
            what: CardFile::Points,
        }),
        ..Default::default()
    };
    let mut write = |name: &str, text: &str| {
        let told = storage
            .card
            .step_blocking(&job(name), || Some(text.to_owned()));
        told == Some(Command::Plan(PlanCommand::Card(CardCommand::Written)))
    };
    assert!(write("a.gpx", "one"));
    assert!(write("a.gpx", "one"), "a flight taken back asks again");
    assert!(!write("a.gpx", "two"));
    let on_card = folder.path().join("card/a.gpx");
    assert_eq!(std::fs::read_to_string(on_card).unwrap(), "one");
    for name in ["../a.gpx", "/tmp/a.gpx", "b/a.gpx", "..", ""] {
        assert!(!write(name, "one"), "{name}");
    }
}

#[test]
fn a_file_that_is_no_plan_or_far_too_long_is_refused() {
    let folder = tempfile::tempdir().unwrap();
    let card = folder.path().join("card");
    let mut unit = Unit::on(folder.path());
    std::fs::write(card.join("bytes.fpl"), [0xff, 0xfe, 0]).unwrap();
    let long = std::fs::File::create(card.join("long.fpl")).unwrap();
    long.set_len(1 << 40).unwrap();
    unit.go_on();
    let mut import = |name: &str| {
        unit.ask(PlanCommand::Card(CardCommand::Import(name.to_owned())));
        unit.outcome().cloned()
    };
    assert!(matches!(import("bytes.fpl"), Some(CardOutcome::BadFile(_))));
    assert_eq!(import("long.fpl"), Some(CardOutcome::CardFault));
}
