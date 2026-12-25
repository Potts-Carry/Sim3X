//! The unit's own switch, and how it goes together with the supply.

use super::*;

#[test]
fn a_unit_is_off_at_once_when_its_own_key_puts_it_out() {
    for state in every_state() {
        let mut unit = unit(state);
        unit.switch_off();
        let next = match state {
            UnitState::Silent => UnitState::Silent,
            _ => UnitState::OffByKey,
        };
        assert_eq!(unit.state(), next, "{state:?}");
        assert!(unit.is_off_by_key());
    }
}

#[test]
fn a_unit_that_is_off_by_key_stays_off_whatever_its_supply_and_faults() {
    for now in [FED, FAULTY, NOT_KNOWN] {
        let next = after(UnitState::OffByKey, now, 1_000.0, &LIMITS);
        assert_eq!(next, UnitState::OffByKey);
    }
}

#[test]
fn a_unit_switched_off_stays_off_when_its_supply_comes_back() {
    let mut unit = unit(UnitState::Working);
    unit.switch_off();
    unit.follow(DARK, 0.25, &LIMITS);
    assert_eq!(unit.state(), UnitState::Silent);
    assert!(unit.is_off_by_key());
    unit.follow(FED, 0.25, &LIMITS);
    assert_eq!(unit.state(), UnitState::OffByKey);
    assert_eq!(unit.times_on(), 7);
}

#[test]
fn a_unit_switched_off_before_the_first_word_of_its_supply_stays_off() {
    let mut unit = Unit::default();
    unit.switch_off();
    unit.follow(FED, 0.25, &LIMITS);
    assert_eq!(unit.state(), UnitState::OffByKey);
    assert_eq!(unit.times_on(), 0);
}

#[test]
fn a_unit_that_is_switched_on_starts_in_the_next_step() {
    let mut unit = unit(UnitState::OffByKey);
    unit.switch_on();
    assert_eq!(unit.state(), UnitState::OffByKey);
    unit.follow(FED, 0.25, &LIMITS);
    assert_eq!(unit.state(), FRESH);
    assert_eq!(unit.times_on(), 8);
}

#[test]
fn a_unit_switched_on_without_supply_waits_for_it() {
    let mut unit = unit(UnitState::OffByKey);
    unit.follow(DARK, 0.25, &LIMITS);
    unit.switch_on();
    unit.follow(DARK, 0.25, &LIMITS);
    assert_eq!(unit.state(), UnitState::Silent);
    unit.follow(FED, 0.25, &LIMITS);
    assert_eq!(unit.state(), FRESH);
    assert_eq!(unit.times_on(), 8);
}

#[test]
fn switching_on_a_unit_that_is_on_changes_nothing() {
    let working = unit(UnitState::Working);
    let mut unit = working;
    unit.switch_on();
    assert_eq!(unit, working);
}

#[test]
fn a_unit_switched_off_and_on_between_two_steps_starts_anew() {
    let mut unit = unit(UnitState::Working);
    unit.switch_off();
    unit.switch_on();
    unit.follow(FED, 0.25, &LIMITS);
    assert_eq!(unit.state(), FRESH);
    assert_eq!(unit.times_on(), 8);
}
