use super::*;

const LIMITS: UnitLimits = UnitLimits {
    starts_in_s: 5.0,
    fails_after_s: 60.0,
};
const FED: Condition = Condition {
    supply: Supply::On,
    is_faulty: false,
};
const FAULTY: Condition = Condition {
    supply: Supply::On,
    is_faulty: true,
};
const DARK: Condition = Condition {
    supply: Supply::Off,
    is_faulty: false,
};
const FAULTY_AND_DARK: Condition = Condition {
    supply: Supply::Off,
    is_faulty: true,
};
const NOT_KNOWN: Condition = Condition {
    supply: Supply::Unknown,
    is_faulty: false,
};
const FRESH: UnitState = UnitState::Starting { for_s: 0.0 };

/// A unit in this state that has come on seven times.
fn unit(state: UnitState) -> Unit {
    Unit {
        state,
        is_off_by_key: state == UnitState::OffByKey,
        times_on: 7,
    }
}

/// What becomes of a unit in `state` after one step.
fn after(state: UnitState, now: Condition, step_s: f64, limits: &UnitLimits) -> UnitState {
    let mut unit = unit(state);
    unit.follow(now, step_s, limits);
    unit.state()
}

fn every_state() -> [UnitState; 7] {
    [
        UnitState::Unknown,
        UnitState::Silent,
        UnitState::OffByKey,
        UnitState::Starting { for_s: 1.0 },
        UnitState::Working,
        UnitState::Failed(Cause::Fault),
        UnitState::Failed(Cause::NotStarted),
    ]
}

mod first;
mod starting;
mod switched;

#[test]
fn a_silent_unit_starts_when_it_is_fed() {
    assert_eq!(after(UnitState::Silent, FED, 0.25, &LIMITS), FRESH);
}

#[test]
fn a_supply_that_is_low_still_feeds_a_unit() {
    let low = Condition {
        supply: Supply::Low { for_s: 0.25 },
        is_faulty: false,
    };
    let next = after(UnitState::Working, low, 0.25, &LIMITS);
    assert_eq!(next, UnitState::Working);
}

#[test]
fn every_state_is_silent_without_supply_even_with_a_fault() {
    for state in every_state() {
        for now in [DARK, FAULTY_AND_DARK] {
            let next = after(state, now, 0.0, &LIMITS);
            assert_eq!(next, UnitState::Silent, "{state:?}");
        }
    }
}

#[test]
fn a_working_unit_goes_on_working() {
    let next = after(UnitState::Working, FED, 1_000.0, &LIMITS);
    assert_eq!(next, UnitState::Working);
}

#[test]
fn a_fault_fails_a_working_unit_for_as_long_as_it_lasts() {
    let failed = UnitState::Failed(Cause::Fault);
    assert_eq!(after(UnitState::Working, FAULTY, 0.0, &LIMITS), failed);
    assert_eq!(after(failed, FAULTY, 1_000.0, &LIMITS), failed);
    assert_eq!(after(failed, FED, 0.0, &LIMITS), UnitState::Working);
}

#[test]
fn only_coming_on_after_having_been_off_raises_the_count() {
    for state in every_state() {
        let mut unit = unit(state);
        unit.switch_on();
        unit.follow(FED, 0.25, &LIMITS);
        let was_off = matches!(state, UnitState::Silent | UnitState::OffByKey);
        assert_eq!(unit.times_on(), 7 + u32::from(was_off), "{state:?}");
    }
}

#[test]
fn going_silent_or_being_switched_off_keeps_the_count() {
    let mut unit = unit(UnitState::Working);
    unit.follow(DARK, 0.25, &LIMITS);
    unit.switch_off();
    unit.follow(FED, 0.25, &LIMITS);
    assert_eq!(unit.times_on(), 7);
}

#[test]
fn the_count_of_coming_on_begins_again_after_its_last_number() {
    let mut unit = Unit {
        times_on: u32::MAX,
        ..unit(UnitState::Silent)
    };
    unit.follow(FED, 0.25, &LIMITS);
    assert_eq!(unit.times_on(), 0);
}

#[test]
fn a_unit_that_is_off_or_starting_is_not_heard_and_any_other_is() {
    let heard = every_state().map(UnitState::is_heard);
    assert_eq!(heard, [true, false, false, false, true, true, true]);
}
