extern crate std;

use std::vec::Vec;

use super::*;

/// A unit whose supply comes after it was off.
fn just_fed() -> Bench {
    let mut bench = Bench::new();
    bench.inputs.is_fed = false;
    bench.wait(STEP_S);
    bench.inputs.is_fed = true;
    bench.wait(STEP_S);
    bench
}

fn is_dark(bench: &Bench) -> bool {
    bench.radio.view().is_none() && bench.radio.start_picture().is_none()
}

// RPW-001
#[test]
fn it_starts_with_supply_and_its_knob_before_the_stop_and_not_with_one_of_them() {
    let mut bench = Bench::of(
        Memory {
            is_past_stop: true,
            ..kept()
        },
        Setup::default(),
    );
    bench.wait(20.0);
    assert!(is_dark(&bench), "supply alone");
    bench.inputs.is_fed = false;
    bench.act(Action::BackFromStop).unwrap();
    bench.wait(20.0);
    assert!(is_dark(&bench), "the knob alone");
    bench.inputs.is_fed = true;
    bench.wait(STEP_S);
    assert!(bench.radio.start_picture().is_some(), "both");
}

#[test]
fn a_unit_whose_supply_is_good_at_first_has_been_working_all_along() {
    let mut radio = SecondRadio::remembered(kept(), Setup::default());
    assert!(radio.is_working(), "before anybody has told of its supply");
    radio.step(&Inputs::default(), STEP_S);
    assert!(radio.is_working());
    assert_eq!(radio.start_picture(), None);
}

#[test]
fn a_unit_whose_supply_is_off_at_first_is_dark_at_once() {
    let mut radio = SecondRadio::remembered(kept(), Setup::default());
    let inputs = Inputs {
        is_fed: false,
        ..Inputs::default()
    };
    radio.step(&inputs, STEP_S);
    assert!(!radio.is_working());
    assert_eq!((radio.view(), radio.state()), (None, None));
}

// RPW-002
#[test]
fn the_keys_are_lit_for_a_moment_at_the_start() {
    let mut bench = just_fed();
    let lit = |bench: &Bench| bench.radio.start_picture().map(|start| start.keys_lit);
    assert_eq!(lit(&bench), Some(true));
    bench.wait(0.75);
    assert_eq!(lit(&bench), Some(true));
    bench.wait(STEP_S);
    assert_eq!(lit(&bench), Some(false));
}

// RPW-004, RPW-005
#[test]
fn the_start_picture_stands_for_its_time_and_the_frequencies_follow_by_themselves() {
    let mut bench = just_fed();
    bench.wait(4.75);
    assert!(bench.radio.start_picture().is_some());
    assert_eq!((bench.radio.view(), bench.radio.state()), (None, None));
    bench.wait(STEP_S);
    assert_eq!(bench.radio.start_picture(), None);
    assert_eq!(bench.page(), None);
    assert!(bench.radio.state().is_some());
}

#[test]
fn a_start_that_loses_its_supply_begins_again() {
    let mut bench = just_fed();
    bench.wait(4.0);
    bench.inputs.is_fed = false;
    bench.wait(STEP_S);
    assert!(is_dark(&bench));
    bench.inputs.is_fed = true;
    bench.wait(5.0);
    assert!(bench.radio.start_picture().is_some());
    bench.wait(STEP_S);
    assert!(bench.radio.is_working());
}

// RPW-006, RPW-007, RPW-010
#[test]
fn past_the_stop_it_counts_down_from_three_over_the_page() {
    let mut bench = Bench::new();
    bench.press(Key::Menu).unwrap();
    let page = bench.page();
    assert_eq!(bench.view().off_in_s, None);
    bench.act(Action::PastStop).unwrap();
    let mut shown = Vec::new();
    while bench.radio.is_working() {
        assert_eq!(bench.page(), page);
        shown.push(bench.view().off_in_s.unwrap());
        bench.wait(STEP_S);
    }
    assert_eq!(shown, [3, 3, 3, 3, 2, 2, 2, 2, 1, 1, 1, 1]);
}

// RPW-008
#[test]
fn at_zero_it_is_dark_and_says_nothing() {
    let mut bench = Bench::new();
    bench.act(Action::PastStop).unwrap();
    bench.wait(2.75);
    assert!(bench.radio.state().is_some());
    bench.wait(STEP_S);
    assert!(is_dark(&bench));
    assert_eq!(bench.radio.state(), None);
    bench.wait(60.0);
    assert!(is_dark(&bench), "it does not come on by itself");
    bench.act(Action::BackFromStop).unwrap();
    bench.wait(STEP_S);
    assert!(bench.radio.start_picture().is_some());
}

// RPW-009
#[test]
fn turned_back_before_zero_it_goes_on_as_it_was() {
    let mut bench = Bench::new();
    let before = bench.radio;
    bench.act(Action::PastStop).unwrap();
    bench.radio.step(&bench.inputs, 2.75);
    bench.act(Action::BackFromStop).unwrap();
    assert_eq!(bench.radio.view(), before.view());
    assert_eq!(bench.radio.memory(), before.memory());
    // The next time it counts from the beginning.
    bench.act(Action::PastStop).unwrap();
    assert_eq!(bench.view().off_in_s, Some(3));
}

// RME-001 and the state of the knob: a unit that was put out stays out.
#[test]
fn put_out_by_its_knob_it_stays_out_when_the_supply_comes_back() {
    let mut bench = Bench::new();
    bench.act(Action::PastStop).unwrap();
    bench.wait(1.0);
    bench.inputs.is_fed = false;
    bench.wait(STEP_S);
    bench.inputs.is_fed = true;
    bench.wait(20.0);
    assert!(is_dark(&bench));
    let again = Bench::of(bench.radio.memory(), Setup::default());
    assert!(is_dark(&again), "and in the next flight");
}

#[test]
fn without_supply_every_key_and_request_is_refused_and_changes_nothing() {
    let mut bench = Bench::on_line();
    bench.inputs.is_fed = false;
    bench.wait(STEP_S);
    let before = bench;
    let swap =
        sim3x_lines::RadioRequest::Com(sim3x_lines::Radio::Second, sim3x_lines::ComRequest::Swap);
    for action in [
        Action::Small(5),
        Action::Outer(1),
        Action::Inner(1),
        Action::Ask(swap),
        Action::Up(Key::Transfer),
    ] {
        assert_eq!(bench.act(action), Err(Refused::UnitSilent), "{action:?}");
        assert_eq!(bench, before, "{action:?}");
    }
    assert_eq!(bench.press(Key::Transfer), Err(Refused::UnitSilent));
    assert_eq!(bench, before);
}

#[test]
fn a_key_that_was_down_before_the_unit_came_on_has_to_be_let_go_first() {
    let mut bench = Bench::new();
    bench.act(Action::Down(Key::Transfer)).unwrap();
    bench.lose_supply(1.0);
    bench.wait(5.0);
    assert_eq!(bench.com(), [119_100, 121_900], "held on");
    bench.act(Action::Up(Key::Transfer)).unwrap();
    assert_eq!(bench.com(), [119_100, 121_900], "let go");
    bench.press(Key::Transfer).unwrap();
    assert_eq!(bench.com(), [121_900, 119_100], "pressed again");
}
