//! From coming on until the unit works or has failed.

use super::*;

#[test]
fn a_unit_works_when_its_start_time_is_over_and_not_before() {
    let nearly = UnitState::Starting { for_s: 4.5 };
    let before = after(nearly, FED, 0.25, &LIMITS);
    assert_eq!(before, UnitState::Starting { for_s: 4.75 });
    assert_eq!(after(before, FED, 0.25, &LIMITS), UnitState::Working);
}

#[test]
fn a_unit_without_a_start_time_works_in_the_step_that_feeds_it() {
    let limits = UnitLimits {
        starts_in_s: 0.0,
        ..LIMITS
    };
    let mut unit = unit(UnitState::Silent);
    unit.follow(FED, 0.0, &limits);
    assert_eq!(unit.state(), UnitState::Working);
    assert_eq!(unit.times_on(), 8);
}

#[test]
fn a_fault_ends_a_start_at_once() {
    let failed = UnitState::Failed(Cause::Fault);
    for state in [UnitState::Silent, UnitState::Starting { for_s: 4.5 }] {
        assert_eq!(after(state, FAULTY, 0.5, &LIMITS), failed, "{state:?}");
    }
}

#[test]
fn a_unit_whose_start_was_ended_by_a_fault_works_when_that_is_gone() {
    let mut unit = unit(UnitState::Starting { for_s: 1.0 });
    unit.follow(FAULTY, 0.25, &LIMITS);
    unit.follow(FED, 0.25, &LIMITS);
    assert_eq!(unit.state(), UnitState::Working);
    assert_eq!(unit.times_on(), 7);
}

#[test]
fn a_start_that_takes_too_long_fails_at_the_limit_and_not_before() {
    let limits = UnitLimits {
        starts_in_s: 100.0,
        ..LIMITS
    };
    let nearly = UnitState::Starting { for_s: 59.5 };
    let before = after(nearly, FED, 0.25, &limits);
    assert_eq!(before, UnitState::Starting { for_s: 59.75 });
    let failed = after(before, FED, 0.25, &limits);
    assert_eq!(failed, UnitState::Failed(Cause::NotStarted));
}

#[test]
fn a_unit_that_did_not_start_tries_again_only_after_it_was_off() {
    let failed = unit(UnitState::Failed(Cause::NotStarted));
    let mut unit = failed;
    for now in [FED, FAULTY, FED] {
        unit.follow(now, 100.0, &LIMITS);
        assert_eq!(unit, failed);
    }
    let mut switched = failed;
    switched.switch_off();
    switched.switch_on();
    unit.follow(DARK, 0.25, &LIMITS);
    for mut unit in [unit, switched] {
        unit.follow(FED, 0.25, &LIMITS);
        assert_eq!(unit.state(), FRESH);
    }
}

#[test]
fn a_long_step_over_both_limits_ends_as_the_earlier_one_says() {
    let started = after(FRESH, FED, 1_000.0, &LIMITS);
    assert_eq!(started, UnitState::Working);
    let slow = UnitLimits {
        starts_in_s: 60.5,
        ..LIMITS
    };
    let failed = after(FRESH, FED, 1_000.0, &slow);
    assert_eq!(failed, UnitState::Failed(Cause::NotStarted));
}

#[test]
fn a_start_exactly_as_long_as_it_may_be_succeeds() {
    let limits = UnitLimits {
        starts_in_s: 60.0,
        ..LIMITS
    };
    let next = after(UnitState::Starting { for_s: 59.0 }, FED, 1.0, &limits);
    assert_eq!(next, UnitState::Working);
}

#[test]
fn the_step_that_feeds_a_unit_does_not_count_as_time_of_its_start() {
    assert_eq!(after(UnitState::Silent, FED, 1_000.0, &LIMITS), FRESH);
}

#[test]
fn a_step_without_a_length_that_can_be_known_does_not_go_on_with_a_start() {
    let starting = UnitState::Starting { for_s: 4.5 };
    for step_s in [0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let next = after(starting, FED, step_s, &LIMITS);
        assert_eq!(next, starting, "{step_s}");
    }
}

#[test]
fn a_start_time_that_is_not_finite_never_makes_a_unit_work() {
    for starts_in_s in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let limits = UnitLimits {
            starts_in_s,
            ..LIMITS
        };
        assert_eq!(after(UnitState::Silent, FED, 1.0, &limits), FRESH);
        let failed = after(FRESH, FED, 60.0, &limits);
        assert_eq!(failed, UnitState::Failed(Cause::NotStarted));
    }
}

#[test]
fn a_longest_start_that_is_not_finite_allows_no_waiting() {
    for fails_after_s in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let limits = UnitLimits {
            fails_after_s,
            ..LIMITS
        };
        let next = after(UnitState::Silent, FED, 1.0, &limits);
        assert_eq!(next, UnitState::Failed(Cause::NotStarted));
    }
}
