use super::*;

/// Which of these steps, each with the level of the key and whether the unit is fed, are presses.
fn presses<const N: usize>(steps: [(bool, bool); N]) -> [bool; N] {
    let mut key = Key::default();
    steps.map(|(is_down, is_fed)| key.follow(is_down, is_fed))
}

#[test]
fn a_key_is_pressed_once_when_it_goes_down() {
    let steps = [(false, true), (true, true), (true, true), (true, true)];
    assert_eq!(presses(steps), [false, true, false, false]);
}

#[test]
fn letting_a_key_go_is_no_press() {
    let steps = [(false, true), (true, true), (false, true)];
    assert_eq!(presses(steps), [false, true, false]);
}

#[test]
fn a_key_that_was_let_go_can_be_pressed_again() {
    let steps = [(false, true), (true, true), (false, true), (true, true)];
    assert_eq!(presses(steps), [false, true, false, true]);
}

#[test]
fn a_key_of_a_unit_without_supply_is_never_pressed() {
    let steps = [(false, false), (true, false), (false, false), (true, false)];
    assert_eq!(presses(steps), [false; 4]);
}

#[test]
fn a_key_already_down_when_power_comes_is_held_until_it_is_let_go() {
    let steps = [
        (true, false),
        (true, true),
        (true, true),
        (false, true),
        (true, true),
    ];
    assert_eq!(presses(steps), [false, false, false, false, true]);
}

#[test]
fn a_key_that_goes_down_in_the_step_in_which_power_comes_is_held() {
    let steps = [(false, false), (true, true), (true, true)];
    assert_eq!(presses(steps), [false; 3]);
}

#[test]
fn a_key_that_is_down_in_the_very_first_step_is_held() {
    assert_eq!(presses([(true, true), (true, true)]), [false; 2]);
}

#[test]
fn a_key_that_goes_down_in_the_step_after_power_came_is_pressed() {
    let steps = [(false, false), (false, true), (true, true)];
    assert_eq!(presses(steps), [false, false, true]);
}

#[test]
fn a_key_held_through_a_loss_of_power_is_not_pressed_again() {
    let steps = [(false, true), (true, true), (true, false), (true, true)];
    assert_eq!(presses(steps), [false, true, false, false]);
}
