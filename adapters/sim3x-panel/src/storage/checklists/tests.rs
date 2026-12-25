//! Checklists that a person puts on the card.

use std::fs;

use sim3x_avionics::demo::Flier;

use super::*;

/// Has the unit look at its card until it has nothing more to tell.
fn look(flier: &mut Flier, file: &mut ChecklistFile) {
    file.looked_again();
    while let Some(command) = file.step_blocking(&flier.suite.checks) {
        flier.ask(command).unwrap();
    }
}

#[test]
fn a_file_brings_its_lists_and_takes_them_away_again() {
    let card = tempfile::tempdir().unwrap();
    let path = card.path().join(NAME);
    let mut flier = Flier::touring();
    let built_in = flier.suite.checklists().len();
    let mut file = ChecklistFile::on(card.path());
    look(&mut flier, &mut file);
    assert_eq!(flier.suite.checklists().len(), built_in);

    fs::write(&path, "# Normal\n## Ours\n- Doors: CLOSED\n").unwrap();
    look(&mut flier, &mut file);
    assert_eq!(flier.suite.checklists()[0].title, "Ours");
    // Avionics that were switched off and on are told anew, without another look.
    flier = Flier::touring();
    let told = file.step_blocking(&flier.suite.checks).unwrap();
    flier.ask(told).unwrap();
    assert_eq!(flier.suite.checklists()[0].title, "Ours");

    fs::write(&path, "# Normal\n## Ours\n- Doors are closed\n").unwrap();
    look(&mut flier, &mut file);
    assert_eq!(flier.suite.checklists().len(), built_in);
    assert_eq!(flier.suite.checks.fault().map(|fault| fault.line), Some(3));

    fs::remove_file(&path).unwrap();
    look(&mut flier, &mut file);
    assert_eq!(flier.suite.checks.fault(), None);
}

#[test]
fn a_file_that_is_no_text_or_has_no_end_is_refused() {
    let card = tempfile::tempdir().unwrap();
    let path = card.path().join(NAME);
    let mut flier = Flier::touring();
    let mut file = ChecklistFile::on(card.path());
    let endless = "# Normal\n## Ours\n- Doors: CLOSED\n".to_owned() + &"\n".repeat(LONGEST);
    for bytes in [&[0x89, 0xff, 0x00, 0x1a][..], endless.as_bytes()] {
        fs::write(&path, bytes).unwrap();
        look(&mut flier, &mut file);
        assert!(flier.suite.checks.fault().is_some(), "{}", bytes.len());
    }
}
