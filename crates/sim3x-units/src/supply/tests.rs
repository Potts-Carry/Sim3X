use super::*;

const LIMITS: SupplyLimits = SupplyLimits {
    least_volts: 9.0,
    rides_through_s: 0.5,
};
const GOOD: SupplyInput = SupplyInput::Volts(28.0);
const BAD: SupplyInput = SupplyInput::Volts(0.0);

/// The supply that follows from `supply` when it is given `input` after `step_s`.
fn after(mut supply: Supply, input: SupplyInput, step_s: f64) -> Supply {
    supply.follow(input, step_s, &LIMITS);
    supply
}

fn every_state() -> [Supply; 4] {
    [
        Supply::Unknown,
        Supply::On,
        Supply::Low { for_s: 0.25 },
        Supply::Off,
    ]
}

#[test]
fn the_first_state_is_unknown_and_feeds_the_unit() {
    assert_eq!(Supply::default(), Supply::Unknown);
    assert!(Supply::default().is_feeding());
}

#[test]
fn only_a_supply_that_is_off_feeds_nothing() {
    let feeding = every_state().map(Supply::is_feeding);
    assert_eq!(feeding, [true, true, true, false]);
}

#[test]
fn enough_volts_switch_every_state_on() {
    for supply in every_state() {
        assert_eq!(after(supply, GOOD, 0.25), Supply::On, "{supply:?}");
    }
}

#[test]
fn a_host_that_tells_of_no_supply_switches_every_state_on() {
    for supply in every_state() {
        let next = after(supply, SupplyInput::NotTold, 0.25);
        assert_eq!(next, Supply::On, "{supply:?}");
    }
}

#[test]
fn too_few_volts_at_the_very_beginning_are_off_at_once() {
    assert_eq!(after(Supply::Unknown, BAD, 0.0), Supply::Off);
}

#[test]
fn too_few_volts_make_a_supply_that_was_on_low_first() {
    assert_eq!(after(Supply::On, BAD, 0.25), Supply::Low { for_s: 0.0 });
}

#[test]
fn a_supply_that_is_off_stays_off_with_too_few_volts() {
    assert_eq!(after(Supply::Off, BAD, 100.0), Supply::Off);
}

#[test]
fn the_least_volts_are_enough_and_a_little_less_is_not() {
    let least = LIMITS.least_volts;
    let at = after(Supply::On, SupplyInput::Volts(least), 0.25);
    assert_eq!(at, Supply::On);
    let under = after(Supply::On, SupplyInput::Volts(least.next_down()), 0.25);
    assert_eq!(under, Supply::Low { for_s: 0.0 });
}

/// XPW-018: the transponder works with a supply of 9 to 33 V.
#[test]
fn the_transponder_works_from_9_to_33_volts_and_not_below() {
    let mut supply = Supply::Off;
    for volts in [9.0, 14.0, 28.0, 33.0] {
        supply.follow(SupplyInput::Volts(volts), 100.0, &LIMITS);
        assert_eq!(supply, Supply::On, "{volts}");
    }
    for _ in 0..2 {
        supply.follow(SupplyInput::Volts(8.99), 0.5, &LIMITS);
    }
    assert_eq!(supply, Supply::Off);
}

#[test]
fn a_gap_just_shorter_than_the_limit_is_ridden_through() {
    let step_s = 0.5_f64.next_down();
    let low = after(Supply::Low { for_s: 0.0 }, BAD, step_s);
    assert_eq!(low, Supply::Low { for_s: step_s });
    assert_eq!(after(low, GOOD, 0.0), Supply::On);
}

#[test]
fn a_gap_as_long_as_the_limit_is_off() {
    let low = after(Supply::Low { for_s: 0.0 }, BAD, 0.25);
    assert_eq!(low, Supply::Low { for_s: 0.25 });
    assert_eq!(after(low, BAD, 0.25), Supply::Off);
}

#[test]
fn each_gap_is_counted_by_itself() {
    let mut supply = Supply::Low { for_s: 0.25 };
    for input in [GOOD, BAD, BAD] {
        supply.follow(input, 0.25, &LIMITS);
    }
    assert_eq!(supply, Supply::Low { for_s: 0.25 });
}

#[test]
fn a_missing_reading_changes_neither_unknown_nor_on_nor_off() {
    for supply in [Supply::Unknown, Supply::On, Supply::Off] {
        let next = after(supply, SupplyInput::NoReading, 100.0);
        assert_eq!(next, supply);
    }
}

#[test]
fn a_low_supply_goes_on_counting_without_a_reading() {
    let low = after(Supply::Low { for_s: 0.0 }, SupplyInput::NoReading, 0.25);
    assert_eq!(low, Supply::Low { for_s: 0.25 });
    assert_eq!(after(low, SupplyInput::NoReading, 0.25), Supply::Off);
}

#[test]
fn volts_that_are_not_finite_are_a_missing_reading() {
    for volts in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        for supply in every_state() {
            assert_eq!(
                after(supply, SupplyInput::Volts(volts), 0.125),
                after(supply, SupplyInput::NoReading, 0.125),
                "{supply:?} at {volts}"
            );
        }
    }
}

#[test]
fn negative_volts_are_too_few() {
    let next = after(Supply::Unknown, SupplyInput::Volts(-28.0), 0.25);
    assert_eq!(next, Supply::Off);
}

#[test]
fn a_step_of_no_length_adds_nothing_to_a_gap() {
    let low = Supply::Low { for_s: 0.25 };
    assert_eq!(after(low, BAD, 0.0), low);
}

#[test]
fn a_step_that_is_negative_or_not_finite_adds_nothing_to_a_gap() {
    let low = Supply::Low { for_s: 0.25 };
    for step_s in [-1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(after(low, BAD, step_s), low, "{step_s}");
    }
}

#[test]
fn a_long_step_makes_a_low_supply_off_but_the_first_low_one_is_not_counted() {
    let low = after(Supply::On, BAD, 1_000.0);
    assert_eq!(low, Supply::Low { for_s: 0.0 });
    assert_eq!(after(low, BAD, 1_000.0), Supply::Off);
}

#[test]
fn least_volts_that_are_not_finite_are_never_reached() {
    for least_volts in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let limits = SupplyLimits {
            least_volts,
            ..LIMITS
        };
        let mut supply = Supply::Off;
        supply.follow(GOOD, 0.25, &limits);
        assert_eq!(supply, Supply::Off, "{least_volts}");
    }
}

#[test]
fn a_gap_whose_limit_is_not_finite_is_not_ridden_through() {
    for rides_through_s in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let limits = SupplyLimits {
            rides_through_s,
            ..LIMITS
        };
        let mut supply = Supply::Low { for_s: 0.0 };
        supply.follow(BAD, 0.0, &limits);
        assert_eq!(supply, Supply::Off, "{rides_through_s}");
    }
}
