//! Updating the databases from the memory card.

use super::super::crew::Crew;
use super::super::databases::{PAGE, card, install, question, send, tell};
use super::Shot;
use crate::unit::act::Act;
use sim3x_avionics::suite::updates::{DatabaseCommand, DatabaseSlot, UpdateOutcome};

/// Power comes on with the card in the slot.
fn power_on(crew: &mut Crew) {
    *crew = Crew::at_startup();
    tell(crew, DatabaseCommand::Slot(card()));
}

fn updating(crew: &mut Crew) {
    power_on(crew);
    crew.tap(&send(DatabaseCommand::UpdateAll));
    tell(crew, DatabaseCommand::Copied(40));
}

pub(super) const SHOTS: &[Shot] = &[
    ("48-update-databases", power_on),
    ("48-update-asking", |crew| {
        power_on(crew);
        crew.tap(&Act::Open(question("a")));
    }),
    ("48-update-running", updating),
    ("48-update-refused", |crew| {
        updating(crew);
        install(crew, UpdateOutcome::Installed);
        install(crew, UpdateOutcome::Damaged);
    }),
    ("48-update-failed", |crew| {
        updating(crew);
        install(crew, UpdateOutcome::Installed);
        install(crew, UpdateOutcome::StorageFault);
    }),
    ("48-update-done", |crew| {
        updating(crew);
        install(crew, UpdateOutcome::Installed);
        install(crew, UpdateOutcome::Installed);
    }),
    ("48-update-from-menu", |crew| {
        tell(crew, DatabaseCommand::Slot(DatabaseSlot::Empty));
        tell(crew, DatabaseCommand::Slot(card()));
        crew.open(PAGE);
    }),
    ("48-update-no-card", |crew| {
        tell(crew, DatabaseCommand::Slot(DatabaseSlot::Empty));
        crew.open(PAGE);
    }),
];
