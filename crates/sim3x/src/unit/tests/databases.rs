//! What the display says of its databases and their days.

use sim_glass::{Knob, Theme, pt};
use sim3x_avionics::command::Command;
use sim3x_avionics::navdata::{Edition, Holds};
use sim3x_avionics::suite::updates::{
    DatabaseCommand, DatabaseSlot, Issue, Offered, UpdateOutcome,
};

use super::crew::Crew;
use super::ink::Ink;
use crate::unit::Key;
use crate::unit::act::{Act, Popup, Tool};
use crate::unit::painter::SCREEN;

#[test]
fn databases_turn_yellow_the_day_they_expire() {
    let mut crew = Crew::at_startup();
    assert!(crew.lettered("Expires 31-DEC-2027") > 0);
    assert!(crew.lettered("ADVISORY ONLY") > 0);
    crew.unit.pass_startup();
    crew.key(Key::Menu);
    crew.key(Key::Menu);
    crew.tap(&Act::Open(Popup::Tool(Tool::More)));
    crew.tap(&Act::Open(Popup::Tool(Tool::Databases)));
    let late = |crew: &Crew| {
        let words = Ink::of(crew.frame()).words;
        let days = words.iter().filter(|word| word.text == "31-DEC-2027");
        days.filter(|word| word.colour == Theme::YELLOW).count()
    };
    assert!(crew.lettered("Effective 01-JAN-2027 to 31-DEC-2027") > 0);
    let now = crew.flier.suite.sensed.utc_s.unwrap() as i64;
    crew.flier.world.editions[0].expires_utc_s = Some(now + 5);
    crew.pass(3.0);
    assert_eq!(late(&crew), 0);
    crew.pass(5.0);
    assert_eq!(late(&crew), 1);
    // Databases that nobody renewed are past their day whatever they say of it.
    crew.flier.world.editions[0].expires_utc_s = Some(now + 5_000);
    crew.pass(0.5);
    assert_eq!(late(&crew), 0);
    assert!(crew.flier.failures.switch("databases-expired", true));
    crew.pass(0.5);
    assert_eq!(late(&crew), 6);
    // BACK returns to the tools it was opened from.
    crew.key(Key::Back);
    assert_eq!(crew.top(), Some(&Popup::Tool(Tool::More)));
}

#[test]
fn the_page_of_the_databases_tells_every_one_and_the_display_itself() {
    let mut crew = Crew::aboard();
    crew.open(Popup::Tool(Tool::Databases));
    for words in [
        "Database Information",
        "Demonstration Country Cycle 2701",
        "Terminal Charts Cycle 2701",
        "Airport Taxiways Cycle 2701",
        "Obstacles Cycle 2701",
        "Airport Directory Cycle 2701",
        "Low Enroute Charts Cycle 2701",
        "Other System Information",
        "System ID: 60002",
        "Unit ID: ",
    ] {
        assert!(crew.lettered(words) > 0, "{words}");
    }
    // Terrain has no cycle and never expires, also where nobody renews anything.
    assert!(crew.flier.failures.switch("databases-expired", true));
    crew.pass(0.5);
    let words = Ink::of(crew.frame()).words;
    let word = |text: &str| words.iter().find(|word| word.text == text).unwrap();
    assert_eq!(word("Terrain").colour, Theme::WHITE);
    let renewed = crew.flier.world.editions.iter();
    let renewed = renewed.filter(|edition| edition.expires_utc_s.is_some());
    let days = words.iter().filter(|word| word.text == "31-DEC-2027");
    assert_eq!(days.count(), renewed.count(), "each in yellow, by itself");
}

#[test]
fn a_database_whose_age_nobody_knows_says_so_in_yellow() {
    let mut crew = Crew::at_startup();
    let yellow = |crew: &Crew, text: &str| {
        let words = Ink::of(crew.frame()).words;
        let mut words = words.iter().filter(|word| word.text == text);
        words.next().map(|word| word.colour == Theme::YELLOW)
    };
    assert_eq!(yellow(&crew, "Date unknown"), None);
    let mut editions = crew.flier.world.editions.iter_mut();
    let directory = editions.find(|edition| edition.holds == Holds::Directory);
    *directory.unwrap() = Edition {
        holds: Holds::Directory,
        coverage: "Airport Directory".to_owned(),
        ..Edition::default()
    };
    crew.pass(0.5);
    assert_eq!(yellow(&crew, "Date unknown"), Some(true));
    assert_eq!(yellow(&crew, "Airport Directory"), Some(true));
    // The ground does not change with the cycles.
    assert_eq!(yellow(&crew, "Terrain"), Some(false));
    crew.unit.pass_startup();
    crew.look();
    crew.open(Popup::Tool(Tool::Databases));
    assert_eq!(yellow(&crew, "Date unknown"), Some(true));
}

/// A database of `file`, `aboard` and on the card, by their cycles.
fn offered(file: &str, coverage: &str, on_card: Option<&str>, aboard: Option<&str>) -> Offered {
    let issue = |cycle: &str| Issue {
        edition: Edition {
            coverage: coverage.to_owned(),
            cycle: cycle.to_owned(),
            effective_utc_s: cycle.parse().ok(),
            ..Edition::default()
        },
        bytes: 1,
    };
    Offered {
        file: file.to_owned(),
        coverage: coverage.to_owned(),
        holds: Holds::Navigation,
        on_card: on_card.map(issue),
        aboard: aboard.map(issue),
    }
}

/// A card with one that is newer, one that is as old, one that is new and one that is damaged.
pub(super) fn card() -> DatabaseSlot {
    DatabaseSlot::Card(vec![
        offered("a", "Procedures and Airways", Some("2613"), Some("2612")),
        offered("b", "Terminal Charts", Some("2613"), Some("2613")),
        offered("c", "Obstacles", Some("2613"), None),
        offered("d", "Airspace", None, Some("2612")),
    ])
}

pub(super) const PAGE: Popup = Popup::Tool(Tool::UpdateDatabases);

pub(super) fn send(command: DatabaseCommand) -> Act {
    Act::Send(Command::Databases(command))
}

pub(super) fn question(file: &str) -> Popup {
    let update = send(DatabaseCommand::Update(file.to_owned()));
    Popup::asking("Update selected database?", update)
}

/// Has the host tell of its work.
pub(super) fn tell(crew: &mut Crew, command: DatabaseCommand) {
    crew.flier.ask(Command::Databases(command)).unwrap();
    crew.pass(0.1);
}

pub(super) fn install(crew: &mut Crew, outcome: UpdateOutcome) {
    tell(crew, DatabaseCommand::Copied(100));
    tell(crew, DatabaseCommand::Ended(outcome));
}

/// How many green checks there are: the crew sees one before each database that needs no
/// update.
fn checks(crew: &Crew) -> usize {
    let lines = Ink::of(crew.frame()).lines;
    let green = lines.iter().filter(|line| line.colour == Theme::GREEN);
    green.filter(|line| line.points.len() == 3).count()
}

#[test]
fn a_card_with_databases_brings_the_page_up_before_anything_else() {
    let mut crew = Crew::at_startup();
    assert_eq!(crew.top(), None);
    tell(&mut crew, DatabaseCommand::Slot(card()));
    assert_eq!(crew.top(), Some(&PAGE));
    for words in [
        "Update Databases",
        "Procedures and Airways 2613",
        "Installed 2612",
        "Terminal Charts 2613",
        "Installed 2613",
        "Not installed",
        "The file on the card is damaged",
        "Update All",
    ] {
        assert!(crew.lettered(words) > 0, "{words}");
    }
    assert_eq!(checks(&crew), 1, "of the charts");
    // The page beneath it is out of reach, and so is everything else.
    assert!(!crew.offers(|act| *act == Act::Continue));
    for key in [Key::Menu, Key::DirectTo, Key::Nearest] {
        crew.key(key);
        assert_eq!(crew.top(), Some(&PAGE), "{key:?}");
        assert!(crew.unit.state.starting);
    }
    // Nothing was installed, so BACK leads on to what is aboard, and the page stays away.
    crew.key(Key::Back);
    assert!(crew.unit.state.starting && crew.top().is_none());
    assert!(crew.offers(|act| *act == Act::Continue));
    tell(&mut crew, DatabaseCommand::Slot(DatabaseSlot::Empty));
    tell(&mut crew, DatabaseCommand::Slot(card()));
    assert_eq!(crew.top(), None);
}

#[test]
fn update_all_installs_what_is_newer_and_back_starts_the_unit_again() {
    let mut crew = Crew::at_startup();
    tell(&mut crew, DatabaseCommand::Slot(card()));
    crew.tap(&send(DatabaseCommand::UpdateAll));
    tell(&mut crew, DatabaseCommand::Copied(40));
    assert!(crew.lettered("Updating 40%") > 0);
    assert!(crew.lettered("Waiting") > 0);
    assert!(crew.lettered("Do not remove the card") > 0);
    // The crew cannot leave it half done.
    crew.key(Key::Back);
    assert_eq!(crew.top(), Some(&PAGE));
    assert!(crew.flier.suite.updates.waiting);
    install(&mut crew, UpdateOutcome::Installed);
    install(&mut crew, UpdateOutcome::CardFault);
    assert_eq!(checks(&crew), 2);
    assert!(crew.lettered("Not updated: the card cannot be read") > 0);
    // There is a way to try again and a way to go on.
    assert!(crew.offers(|act| *act == send(DatabaseCommand::UpdateAll)));
    assert!(crew.lettered("Press the BACK key to finish and reboot") > 0);
    crew.key(Key::Back);
    assert!(crew.flier.suite.updates.restart, "this is for the host");
    assert!(crew.unit.state.starting && crew.top().is_none());
}

#[test]
fn the_knob_is_on_update_all_until_everything_is_installed() {
    let mut crew = Crew::at_startup();
    // What the knob is on wears the cyan frame.
    let framed = |crew: &Crew| crew.unit.on_knob().is_some();
    assert!(!framed(&crew));
    tell(&mut crew, DatabaseCommand::Slot(card()));
    assert!(framed(&crew), "the button");
    crew.press(Knob::Right);
    assert_eq!(crew.flier.suite.updates.left(), 2);
    assert!(!framed(&crew));
    install(&mut crew, UpdateOutcome::Installed);
    install(&mut crew, UpdateOutcome::Installed);
    assert_eq!(checks(&crew), 3);
    assert!(!crew.offers(|act| *act == send(DatabaseCommand::UpdateAll)));
    assert!(!framed(&crew));
    assert!(crew.lettered("Press the BACK key to finish and reboot") > 0);
}

#[test]
fn a_file_that_proves_damaged_is_not_tried_again() {
    let mut crew = Crew::at_startup();
    tell(&mut crew, DatabaseCommand::Slot(card()));
    crew.tap(&send(DatabaseCommand::UpdateAll));
    install(&mut crew, UpdateOutcome::Installed);
    install(&mut crew, UpdateOutcome::Damaged);
    assert!(crew.lettered("Not updated: the file is damaged") > 0);
    assert!(!crew.offers(|act| *act == send(DatabaseCommand::UpdateAll)));
    assert!(!crew.offers(|act| *act == Act::Open(question("c"))));
    assert_eq!(crew.unit.on_knob(), None);
    let words = Ink::of(crew.frame()).words;
    let mut words = words.iter();
    let told = words.find(|word| word.text == "Press the BACK key to finish and reboot");
    let middle = told.map(|word| word.at.x);
    assert_eq!(middle, Some(SCREEN.centre().x), "alone on the bar");
}

#[test]
fn the_page_and_the_bar_at_its_foot_fill_the_display() {
    let mut crew = Crew::at_startup();
    tell(&mut crew, DatabaseCommand::Slot(card()));
    let ink = Ink::of(crew.frame());
    let foot = |x| {
        let there = ink.fills.iter().rev();
        let mut there = there.filter(|fill| fill.over.contains(pt(x, SCREEN.bottom() - 1.0)));
        there.next().map(|fill| fill.colour)
    };
    let bar = foot(1.0);
    assert!(bar.is_some() && bar != Some(Theme::WINDOW));
    assert_eq!(bar, foot(SCREEN.right() - 1.0));
}

#[test]
fn a_touch_on_one_database_asks_before_it_is_updated() {
    let mut crew = Crew::at_startup();
    tell(&mut crew, DatabaseCommand::Slot(card()));
    crew.tap(&Act::Open(question("c")));
    assert!(crew.lettered("Update selected database?") > 0);
    let words = Ink::of(crew.frame()).words;
    let across = |text: &str| words.iter().find(|word| word.text == text).unwrap().at.x;
    assert!(across("No") < across("Yes"), "what refuses is at the left");
    // BACK is as good as No.
    crew.key(Key::Back);
    assert_eq!(crew.top(), Some(&PAGE));
    crew.tap(&Act::Open(question("c")));
    crew.tap(&Act::Close);
    assert_eq!(crew.flier.suite.updates.left(), 0);
    crew.tap(&Act::Open(question("c")));
    crew.tap_on(|act| matches!(act, Act::All(_)));
    assert_eq!(crew.top(), Some(&PAGE));
    assert_eq!(crew.flier.suite.updates.wanted(), Some("c"));
    assert!(
        !crew.offers(|act| *act == Act::Open(question("c"))),
        "it is under way"
    );
    // One that is as new can be loaded again; one that is damaged cannot.
    assert!(crew.offers(|act| *act == Act::Open(question("b"))));
    assert!(!crew.offers(|act| *act == Act::Open(question("d"))));
}

#[test]
fn menu_on_the_information_leads_to_the_update() {
    let mut crew = Crew::aboard();
    let update = |crew: &mut Crew| {
        crew.key(Key::Menu);
        crew.key(Key::Menu);
        crew.tap(&Act::Open(Popup::Tool(Tool::More)));
        crew.tap(&Act::Open(Popup::Tool(Tool::Databases)));
        crew.key(Key::Menu);
        assert_eq!(crew.top(), Some(&PAGE));
    };
    update(&mut crew);
    for (slot, words) in [
        (DatabaseSlot::Fixed, "Databases cannot be updated here"),
        (DatabaseSlot::Card(Vec::new()), "No Databases on the Card"),
        (DatabaseSlot::Empty, "No Memory Card"),
    ] {
        tell(&mut crew, DatabaseCommand::Slot(slot));
        assert!(crew.lettered(words) > 0, "{words}");
        assert!(!crew.offers(|act| *act == send(DatabaseCommand::UpdateAll)));
    }
    // A card that is put in now shows here, and does not take the screen by itself.
    tell(&mut crew, DatabaseCommand::Slot(card()));
    crew.tap(&send(DatabaseCommand::UpdateAll));
    crew.key(Key::Back);
    assert_eq!(
        crew.top(),
        Some(&Popup::Tool(Tool::Databases)),
        "copying goes on"
    );
    install(&mut crew, UpdateOutcome::Installed);
    install(&mut crew, UpdateOutcome::Installed);
    assert!(!crew.unit.state.starting, "the crew says when");
    crew.key(Key::Menu);
    crew.key(Key::Back);
    assert!(crew.unit.state.starting && crew.flier.suite.updates.restart);
}
