//! Checklists from the card beside those of the aircraft.

use alloc::borrow::ToOwned;

use super::*;
use crate::checklists::ChecklistFlaw;
use crate::command::Command;
use crate::demo::Flier;

const OURS: &str = "# Normal\n## Ours\n- Doors: CLOSED\n> Both of them.\n- Belts: ON";

fn insert(flier: &mut Flier, text: Option<&str>) {
    let card = CheckCommand::Card(text.map(ToOwned::to_owned));
    flier.ask(Command::Check(card)).unwrap();
}

fn tick(flier: &mut Flier, list: usize, item: usize) -> Result<(), Refusal> {
    flier.ask(Command::Check(CheckCommand::Item(list, item, true)))
}

#[test]
fn the_lists_of_the_card_stand_in_for_those_of_the_aircraft() {
    let mut flier = Flier::touring();
    let built_in = flier.suite.aircraft.checklists.clone();
    assert_eq!(flier.suite.checklists(), built_in);
    tick(&mut flier, 1, 0).unwrap();
    insert(&mut flier, Some(OURS));
    assert_eq!(flier.suite.checklists().len(), 1);
    assert_eq!(flier.suite.checklists()[0].title, "Ours");
    assert_eq!(flier.suite.checks.done(1), 0, "of the other lists");

    tick(&mut flier, 0, 0).unwrap();
    assert_eq!(tick(&mut flier, 0, 1), Err(Refusal::NoSuchItem), "a note");
    tick(&mut flier, 0, 2).unwrap();
    assert_eq!(flier.suite.checks.done(0), 2);
    // The host tells the same again after it has looked at the card.
    insert(&mut flier, Some(OURS));
    assert!(flier.suite.checks.is_ticked(0, 2));

    insert(&mut flier, None);
    assert_eq!(flier.suite.checklists(), built_in);
    assert_eq!(flier.suite.checks.done(0), 0);
}

#[test]
fn a_file_with_a_mistake_leaves_the_lists_of_the_aircraft_and_is_told_of() {
    let mut flier = Flier::touring();
    let built_in = flier.suite.aircraft.checklists.clone();
    insert(&mut flier, Some("# Normal\n## Ours\n- Doors"));
    assert_eq!(flier.suite.checklists(), built_in);
    let fault = flier.suite.checks.fault().unwrap();
    assert_eq!((fault.line, fault.flaw), (3, ChecklistFlaw::NoResponse));
    let told = |flier: &Flier| {
        let messages = flier.suite.alerts.messages.iter();
        let words = "Checklist file, line 3: no response";
        messages.filter(|message| message.text == words).count()
    };
    assert_eq!(told(&flier), 1);
    insert(&mut flier, Some("# Normal\n## Ours\n- Doors"));
    assert_eq!(told(&flier), 1, "it is told once");
    insert(&mut flier, Some(OURS));
    assert_eq!(flier.suite.checks.fault(), None);
    assert_eq!(flier.suite.checklists()[0].title, "Ours");
}
