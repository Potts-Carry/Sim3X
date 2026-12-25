//! Until the first word of the supply, and what it makes of the unit.

use super::*;

#[test]
fn a_new_unit_is_unknown_and_has_never_come_on() {
    let unit = Unit::default();
    assert_eq!(unit.state(), UnitState::Unknown);
    assert_eq!(unit.times_on(), 0);
    assert!(!unit.is_off_by_key());
}

#[test]
fn a_unit_stays_unknown_while_its_supply_is() {
    let faulty = Condition {
        is_faulty: true,
        ..NOT_KNOWN
    };
    for now in [NOT_KNOWN, faulty] {
        let next = after(UnitState::Unknown, now, 1_000.0, &LIMITS);
        assert_eq!(next, UnitState::Unknown);
    }
}

#[test]
fn a_first_word_that_is_good_finds_the_unit_working_without_a_start() {
    let mut unit = Unit::default();
    unit.follow(FED, 0.0, &LIMITS);
    assert_eq!(unit.state(), UnitState::Working);
    assert_eq!(unit.times_on(), 0);
}

#[test]
fn a_first_word_that_is_bad_finds_the_unit_silent_and_it_starts_later() {
    let mut unit = Unit::default();
    unit.follow(DARK, 0.25, &LIMITS);
    assert_eq!(unit.state(), UnitState::Silent);
    assert_eq!(unit.times_on(), 0);
    unit.follow(FED, 0.25, &LIMITS);
    assert_eq!(unit.state(), FRESH);
    assert_eq!(unit.times_on(), 1);
}

#[test]
fn a_fault_at_the_first_good_word_is_that_of_a_unit_that_had_started() {
    let failed = after(UnitState::Unknown, FAULTY, 0.25, &LIMITS);
    assert_eq!(failed, UnitState::Failed(Cause::Fault));
}

#[test]
fn a_unit_remembered_as_put_out_by_its_own_key_is_off_whatever_its_supply() {
    let remembered = Unit::remembered(true);
    assert_eq!(remembered.state(), UnitState::OffByKey);
    for now in [NOT_KNOWN, FED, FAULTY] {
        let mut unit = remembered;
        unit.follow(now, 1_000.0, &LIMITS);
        assert_eq!(unit, remembered, "{now:?}");
    }
    let mut unit = remembered;
    unit.follow(DARK, 0.25, &LIMITS);
    assert_eq!(unit.state(), UnitState::Silent);
    unit.follow(FED, 0.25, &LIMITS);
    assert_eq!(unit, remembered);
}

#[test]
fn a_unit_remembered_as_on_is_like_a_new_one() {
    assert_eq!(Unit::remembered(false), Unit::default());
}

#[test]
fn a_unit_remembered_as_off_starts_when_its_own_key_puts_it_on() {
    let mut unit = Unit::remembered(true);
    unit.switch_on();
    unit.follow(FED, 0.25, &LIMITS);
    assert_eq!(unit.state(), FRESH);
    assert_eq!(unit.times_on(), 1);
}
