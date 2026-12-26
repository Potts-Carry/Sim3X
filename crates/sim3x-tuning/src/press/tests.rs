use super::*;

#[test]
fn a_key_is_held_once_at_its_limit_and_then_spent() {
    let mut press = Press::Down { for_s: 0.0 };
    let held = [0.5, 0.75, 0.25, 5.0].map(|step_s| press.is_held(step_s, 1.5));
    assert_eq!(held, [false, false, true, false]);
    assert_eq!(press, Press::Spent);
    assert!(!press.waits());
}

#[test]
fn a_key_that_is_up_is_never_held() {
    let mut press = Press::default();
    assert!(!press.is_held(10.0, 1.5));
    assert_eq!((press, press.waits()), (Press::Up, false));
}
