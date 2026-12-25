//! The code for visual rules, and the identification.

use super::*;

fn ident_left(unit: &Transponder) -> f64 {
    state(unit).ident_left.get()
}

fn has_pulse(unit: &Transponder) -> bool {
    let answer = unit.answer(Interrogation::Selective).unwrap();
    assert_eq!(answer.ident, unit.broadcast().unwrap().ident);
    answer.ident
}

// XCD-013, XCD-015, XCD-016
#[test]
fn the_visual_key_changes_between_its_code_and_the_one_before() {
    let mut unit = flying(ALTITUDE);
    dial(&mut unit, &[4, 2, 7, 1]);
    for expected in [Code::VISUAL, code(0o4271), Code::VISUAL, code(0o4271)] {
        assert_eq!(press(&mut unit, Key::Visual), Ok(()));
        assert_eq!(code_of(&unit), expected);
    }
    // A code chosen since then is the one before.
    dial(&mut unit, &[0, 1, 2, 3]);
    for expected in [Code::VISUAL, code(0o0123)] {
        assert_eq!(press(&mut unit, Key::Visual), Ok(()));
        assert_eq!(code_of(&unit), expected);
    }
}

// XCD-014
#[test]
fn the_visual_code_is_1200_unless_the_installer_set_another() {
    assert_eq!(Setup::default().visual_code, code(0o1200));
    let mut unit = unit_with(Setup {
        visual_code: code(0o7000),
        ..Setup::default()
    });
    dial(&mut unit, &[1, 2, 0, 0]);
    for expected in [0o7000, 0o1200, 0o7000] {
        assert_eq!(press(&mut unit, Key::Visual), Ok(()));
        assert_eq!(code_of(&unit), code(expected));
    }
}

// XCD-015: assumed, for a visual code that was entered by hand.
#[test]
fn the_visual_key_on_a_visual_code_dialled_by_hand_gives_the_code_replaced_last() {
    let mut unit = flying(ALTITUDE);
    assert_eq!(press(&mut unit, Key::Visual), Ok(()));
    assert_eq!(code_of(&unit), Code::VISUAL, "none was ever replaced");
    dial(&mut unit, &[4, 2, 7, 1]);
    for _ in 0..2 {
        assert_eq!(press(&mut unit, Key::Visual), Ok(()));
    }
    dial(&mut unit, &[1, 2, 0, 0]);
    assert_eq!(press(&mut unit, Key::Visual), Ok(()));
    assert_eq!(code_of(&unit), code(0o4271));
}

// XCD-017
#[test]
fn the_identification_pulse_is_sent_for_18_seconds() {
    for mode in [ON, ALTITUDE] {
        let mut unit = flying(mode);
        assert!(!has_pulse(&unit));
        assert_eq!(press(&mut unit, Key::Ident), Ok(()));
        assert_eq!(ident_left(&unit), 18.0);
        run(&mut unit, &at(Place::Air), 17.875);
        assert!(has_pulse(&unit));
        assert_eq!(ident_left(&unit), STEP_S);
        unit.step(&at(Place::Air), STEP_S);
        assert!(!has_pulse(&unit));
        assert_eq!(ident_left(&unit), 0.0);
    }
}

// XCD-019
#[test]
fn in_standby_identifying_is_refused() {
    let mut unit = flying(STANDBY);
    for order in [
        Order::Key(Key::Ident),
        Order::Line(TransponderRequest::Ident),
    ] {
        assert_eq!(unit.work(order), Err(Refused::KeyInhibited));
        assert_eq!(ident_left(&unit), 0.0);
    }
    assert_eq!(press(&mut unit, Key::Mode(ALTITUDE)), Ok(()));
    assert!(!has_pulse(&unit), "it does not come later either");
}

// XCD-020
#[test]
fn a_second_press_begins_the_pulse_anew() {
    let mut unit = flying(ALTITUDE);
    assert_eq!(press(&mut unit, Key::Ident), Ok(()));
    run(&mut unit, &at(Place::Air), 10.0);
    assert_eq!(ident_left(&unit), 8.0);
    let request = TransponderRequest::Ident;
    assert_eq!(ask(&mut unit, request), Ok(()));
    assert_eq!(ident_left(&unit), 18.0);
}
