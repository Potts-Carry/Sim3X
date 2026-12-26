use sim3x_avionics::time::STEP;

use super::*;

/// The steps of so many frames of `dt_s`.
fn steps(pace: &mut Pace, frames: u32, dt_s: f64) -> Vec<Step> {
    let mut steps = Vec::new();
    for _ in 0..frames {
        steps.extend(pace.frame(dt_s));
    }
    steps
}

#[test]
fn the_steps_are_of_one_length_at_every_frame_rate() {
    // Long enough for a loss of less than a microsecond a frame to show.
    for rate in [24, 30, 50, 60, 90, 144] {
        let dt_s = 1.0 / f64::from(rate);
        let steps = steps(&mut Pace::default(), rate * 1_000, dt_s);
        // The last one may be a hair away.
        let count = steps.len();
        assert!((49_999..=50_000).contains(&count), "{rate}: {count}");
        assert!(steps[0].tick.is_gap(), "nobody knows what was before it");
        for step in &steps[1..] {
            assert_eq!(step.tick.since_last(), Some(STEP), "{rate}");
            assert!(step.before_s < dt_s, "{rate}: {step:?}");
        }
    }
}

#[test]
fn a_long_frame_is_one_step_and_a_gap() {
    let mut pace = Pace::default();
    steps(&mut pace, 10, 0.02);
    let long = steps(&mut pace, 1, 0.5);
    assert_eq!(long.len(), 1);
    assert_eq!(long[0].tick.since_last(), Some(Duration::from_millis(500)));
    assert!(long[0].tick.is_gap());
    let next = steps(&mut pace, 1, 0.02);
    assert!(!next[0].tick.is_gap());
}

#[test]
fn time_that_is_none_brings_no_step() {
    let mut pace = Pace::default();
    for dt_s in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(steps(&mut pace, 1, dt_s).is_empty(), "{dt_s}");
    }
}

#[test]
fn avionics_that_start_again_begin_with_a_gap() {
    let mut pace = Pace::default();
    steps(&mut pace, 10, 0.02);
    pace.restart();
    let first = steps(&mut pace, 1, 0.02);
    assert_eq!(first[0].tick.since_last(), None);
}
