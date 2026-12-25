//! Checklists of the memory card.

use sim_glass::Theme;
use sim3x_avionics::command::{CheckCommand, Command};

use super::crew::Crew;
use super::ink::Ink;
use crate::unit::Key;
use crate::unit::act::{Act, Page, Popup};

/// What a crew might write.
pub(super) const OURS: &str = "# Normal
## Before Our Start
- Preflight inspection: COMPLETE
- Passenger briefing: COMPLETE
> The auxiliary pump stays off until the mixture is rich. With a warm engine leave it off \
and hold the throttle a little open instead.
- Fuel selector: BOTH
# Emergency
## Engine Fire During Start
! Leave the aircraft at once if the fire goes on.
- Mixture: IDLE CUT OFF
- Master switch: OFF";

pub(super) fn insert(crew: &mut Crew, text: Option<&str>) {
    let card = CheckCommand::Card(text.map(str::to_owned));
    crew.flier.ask(Command::Check(card)).unwrap();
    crew.unit.state.show(Page::Checklists);
    crew.pass(0.1);
}

fn item(list: usize, item: usize) -> Act {
    Act::Send(Command::Check(CheckCommand::Item(list, item, true)))
}

#[test]
fn a_file_on_the_card_brings_its_lists_with_their_notes_and_warnings() {
    let mut crew = Crew::aboard();
    insert(&mut crew, Some(OURS));
    assert!(crew.lettered("Before Our Start") > 0);
    assert!(crew.lettered("0/3") > 0, "a note is nothing to check");
    crew.tap(&Act::Open(Popup::Checklist(0)));
    assert!(crew.lettered("The auxiliary pump") > 0);
    assert!(crew.lettered("instead.") > 0, "to its end");
    assert!(!crew.offers(|act| *act == item(0, 2)));
    for check in [0, 1, 3] {
        crew.tap(&item(0, check));
    }
    crew.tap(&Act::Instead(Popup::Checklist(1)));
    let words = Ink::of(crew.frame()).words;
    let warning = words.iter().find(|word| word.text.starts_with("Leave the"));
    assert_eq!(warning.unwrap().colour, Theme::YELLOW);
    crew.key(Key::Back);
    assert!(crew.lettered("3/3") > 0);
    // The card goes while a list of it is open: those of the aircraft are back.
    crew.open(Popup::Checklist(1));
    crew.flier.send(Command::Check(CheckCommand::Card(None)));
    crew.pass(0.1);
    assert_eq!(crew.lettered("Leave the aircraft"), 0);
    crew.key(Key::Back);
    assert_eq!(crew.top(), None);
    let built_in = crew.flier.suite.aircraft.checklists[0].title.clone();
    assert!(crew.lettered(&built_in) > 0);
}

#[test]
fn a_file_that_is_refused_is_told_above_the_lists_of_the_aircraft() {
    let mut crew = Crew::aboard();
    insert(&mut crew, Some("# Normal\n## Ours\n- Doors closed"));
    let words = "Checklist file, line 3: no response";
    let told = Ink::of(crew.frame()).words;
    let told = told.iter().find(|word| word.text == words);
    assert_eq!(told.unwrap().colour, Theme::YELLOW);
    assert!(crew.offers(|act| *act == Act::Open(Popup::Checklist(0))));
    // It is a new message too, which stands over the foot of the page for a while.
    assert_eq!(crew.lettered(words), 2);
    crew.pass(10.0);
    crew.pass(0.1);
    assert_eq!(crew.lettered(words), 1);
    insert(&mut crew, Some(OURS));
    assert_eq!(crew.lettered(words), 0);
}
