use super::*;

const FRAME_S: f64 = 0.0625;

/// Ten feet a second, frame after frame from `from_ft` on: what it tells in each.
fn climbing(climb: &mut Climb, from_ft: f64, frames: u32, begins_at: Option<f64>) -> f64 {
    let at = |frame: u32| from_ft + 10.0 * FRAME_S * f64::from(frame);
    (0..frames).fold(0.0, |_, frame| climb.follow(at(frame), FRAME_S, begins_at))
}

#[test]
fn it_begins_with_the_rate_of_the_satellites() {
    let mut climb = Climb::default();
    assert_eq!(climb.follow(3_000.0, FRAME_S, Some(-900.0)), -900.0);
    // From then on it goes by the pressure alone.
    let next = climb.follow(3_000.0, FRAME_S, Some(5_000.0));
    assert!((-900.0..-700.0).contains(&next), "{next}");
    let jumped = climb.follow(9_000.0, FRAME_S, Some(300.0));
    assert_eq!(jumped, 300.0, "it was put there");
}

#[test]
fn without_one_it_measures_for_half_a_second() {
    let mut climb = Climb::default();
    assert_eq!(climbing(&mut climb, 3_000.0, 8, None), 0.0);
    let half = climbing(&mut Climb::default(), 3_000.0, 9, None);
    assert!((half - 600.0).abs() < 1e-6, "{half}");
    // The same after a jump.
    assert_eq!(climbing(&mut climb, 9_000.0, 8, None), 0.0);
    // A receiver that finds its position meanwhile changes nothing.
    let half = climb.follow(9_005.0, FRAME_S, Some(-900.0));
    assert!((half - 600.0).abs() < 1e-6, "{half}");
}

#[test]
fn it_goes_on_while_the_altitude_cannot_be_measured() {
    let mut climb = Climb::default();
    assert_eq!(climb.reckon(1.0), None);
    climb.follow(3_000.0, FRAME_S, Some(600.0));
    assert_eq!(climb.reckon(1.0), Some([3_010.0, 600.0]));
    // While it measures it stays where it is, and begins anew afterwards.
    let mut climb = Climb::default();
    climbing(&mut climb, 3_000.0, 5, None);
    assert_eq!(climb.reckon(1.0), Some([3_002.5, 0.0]));
    assert_eq!(climbing(&mut climb, 3_010.0, 8, None), 0.0);
    let half = climbing(&mut climb, 3_015.0, 1, None);
    assert!((half - 600.0).abs() < 1e-6, "{half}");
}
