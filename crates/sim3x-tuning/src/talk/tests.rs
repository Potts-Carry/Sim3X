use super::*;

const LIMIT_S: f64 = 30.0;

/// Whether the key sends, whether it is stuck, and what the line says of its time.
fn seen(key: TalkKey) -> (bool, bool, Option<f64>) {
    let told = key.stuck(LIMIT_S).map(|stuck| stuck.held.unwrap().get());
    (key.sends(LIMIT_S), key.is_stuck(LIMIT_S), told)
}

#[test]
fn a_key_sends_until_its_limit_and_again_after_it_was_let_go() {
    let mut key = TalkKey::default();
    assert_eq!(seen(key), (false, false, None));
    // The step in which it goes down is no time of it.
    key.follow(true, 100.0);
    assert_eq!(seen(key), (true, false, None));
    key.follow(true, 29.75);
    assert_eq!(seen(key), (true, false, None));
    key.follow(true, 0.25);
    assert_eq!(seen(key), (false, true, Some(30.0)));
    key.follow(true, 5.0);
    assert_eq!(seen(key), (false, true, Some(35.0)));
    key.follow(false, 0.25);
    assert_eq!(seen(key), (false, false, None));
    key.follow(true, 0.25);
    assert_eq!(seen(key), (true, false, None));
}

#[test]
fn the_limit_is_that_of_the_unit() {
    let mut key = TalkKey::default();
    key.follow(true, 0.0);
    key.follow(true, 32.0);
    assert_eq!(
        [30.0, 35.0].map(|limit_s| key.is_stuck(limit_s)),
        [true, false]
    );
}
