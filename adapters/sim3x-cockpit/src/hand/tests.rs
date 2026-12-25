//! Where a click in the cockpit lands on the picture.

use super::*;

const SIZE: [u32; 2] = [1_024, 768];

fn touched(said: Option<Said>) -> (Phase, [f32; 2]) {
    match said {
        Some(Said::Touch { phase, at }) => (phase, at),
        other => panic!("no touch but {other:?}"),
    }
}

#[test]
fn the_lowest_texel_is_the_last_row() {
    let mut hand = Hand::over(SIZE);
    hand.point(Some([0, 0]));
    assert_eq!(touched(hand.press()), (Phase::Down, [0.5, 767.5]));
    hand.point(Some([1_023, 767]));
    assert_eq!(touched(hand.drag()), (Phase::Move, [1_023.5, 0.5]));
}

#[test]
fn a_finger_that_leaves_the_screen_is_lifted_at_its_edge() {
    let mut hand = Hand::over(SIZE);
    hand.point(Some([10, 10]));
    hand.press();
    hand.point(None);
    assert_eq!(hand.drag(), None);
    assert!(hand.takes_clicks());
    assert_eq!(touched(hand.lift(Phase::Up)), (Phase::Up, [10.5, 757.5]));
    assert!(!hand.takes_clicks());
    assert_eq!(hand.lift(Phase::Up), None);
}

#[test]
fn beside_the_screen_nothing_is_touched() {
    let mut hand = Hand::over(SIZE);
    assert_eq!(hand.press(), None);
    assert_eq!(hand.turn_wheel(1), None);
    hand.point(Some([5, 5]));
    assert_eq!(hand.turn_wheel(0), None);
    let turned = Said::Wheel {
        at: [5.5, 762.5],
        rows: -2.0,
    };
    assert_eq!(hand.turn_wheel(-2), Some(turned));
}
