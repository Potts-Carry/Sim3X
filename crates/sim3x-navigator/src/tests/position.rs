use super::*;

fn state(bench: &Bench) -> Navigation {
    bench.unit.navigation().unwrap()
}

// NGP-019, NMS-048
#[test]
fn satellites_may_be_too_few_for_five_seconds_and_then_navigation_is_lost() {
    let mut bench = Bench::new();
    bench.inputs.satellites.are_too_few = true;
    bench.wait(5.25);
    assert_eq!(state(&bench), Navigation::Working);
    assert_eq!(bench.messages(), []);
    bench.wait(STEP_S);
    assert_eq!(state(&bench), Navigation::Lost(Loss::TooFewSatellites));
    assert_eq!(bench.messages(), [Message::TooFewSatellites]);
    assert_eq!(bench.unit.position(), None);
}

// NGP-019
#[test]
fn a_gap_that_ends_in_time_loses_nothing_and_the_next_one_counts_anew() {
    let mut bench = Bench::new();
    for _ in 0..3 {
        bench.inputs.satellites.are_too_few = true;
        bench.wait(4.0);
        bench.inputs.satellites.are_too_few = false;
        bench.wait(STEP_S);
        assert_eq!(state(&bench), Navigation::Working);
    }
}

// NGP-020, NMS-047, NMS-049
#[test]
fn a_wrong_position_and_a_silent_receiver_lose_navigation_at_once() {
    let mut bench = Bench::new();
    bench.inputs.satellites.is_erroneous = true;
    bench.wait(STEP_S);
    assert_eq!(state(&bench), Navigation::Lost(Loss::Erroneous));
    assert_eq!(bench.messages(), [Message::ErroneousPosition]);
    bench.inputs.satellites.is_erroneous = false;
    bench.inputs.faults.satellites.is_silent = true;
    bench.wait(STEP_S);
    assert_eq!(state(&bench), Navigation::Lost(Loss::Receiver));
    assert_eq!(bench.messages(), [Message::ReceiverFailed]);
    assert_eq!(bench.unit.position(), None);
}

#[test]
fn navigation_is_back_with_the_first_good_solution() {
    let mut bench = Bench::new();
    bench.inputs.satellites.report = None;
    bench.wait(8.0);
    bench.inputs = healthy();
    bench.wait(STEP_S);
    assert_eq!(state(&bench), Navigation::Working);
    assert_eq!(bench.unit.position(), Some(report()));
    assert_eq!(bench.messages(), []);
}

// NGP-017, NMS-062
#[test]
fn without_integrity_it_goes_on_and_says_so_in_amber_and_with_a_message() {
    let mut bench = Bench::new();
    bench.inputs.satellites.has_lost_integrity = true;
    bench.wait(60.0);
    assert_eq!(state(&bench), Navigation::WithoutIntegrity);
    let sign = bench.view().bar.state.unwrap();
    assert_eq!((sign.as_str(), sign.ink()), ("LOI", Ink::Amber));
    assert_eq!(bench.messages(), [Message::LossOfIntegrity]);
    assert!(bench.unit.position().is_some());
    bench.inputs.satellites.has_lost_integrity = false;
    bench.wait(STEP_S);
    assert_eq!(bench.view().bar.state, None);
}

// NMS-052
#[test]
fn before_the_first_position_nothing_is_lost_and_a_long_search_is_told() {
    let mut bench = Bench::new();
    bench.inputs.satellites = Satellites::NONE;
    bench.lose_supply();
    bench.wait(60.0);
    assert_eq!(state(&bench), Navigation::Acquiring);
    assert_eq!(bench.unit.position(), None);
    for touch in [Touch::Anywhere, Touch::Continue, Touch::Continue] {
        bench.touch(touch).unwrap();
    }
    assert_eq!(bench.messages(), []);
    bench.inputs.satellites.searches_long = true;
    bench.wait(STEP_S);
    assert_eq!(bench.messages(), [Message::SearchingSky]);
    bench.inputs = healthy();
    bench.wait(STEP_S);
    assert_eq!(bench.messages(), []);
}

#[test]
fn a_receiver_that_failed_before_its_first_position_goes_on_searching_afterwards() {
    let mut bench = Bench::new();
    bench.inputs.satellites = Satellites::NONE;
    bench.inputs.faults.satellites.is_silent = true;
    bench.lose_supply();
    assert_eq!(state(&bench), Navigation::Lost(Loss::Receiver));
    bench.inputs.faults.satellites.is_silent = false;
    bench.wait(STEP_S);
    assert_eq!(state(&bench), Navigation::Acquiring);
}
