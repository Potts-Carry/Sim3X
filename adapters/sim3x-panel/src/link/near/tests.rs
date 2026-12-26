//! States for a display on this computer, by a clock of the tests' own.

use super::*;

/// How long after the last state each one is shown, ms, in ten seconds of frames as far apart
/// as `gaps` has them in turn, µs. The two seconds before are left out: how far apart the
/// frames are has to be known first.
fn between_states(gaps: &[u64]) -> Vec<f64> {
    let began = Instant::now();
    let (mut near, mut frames, mut at) = (Near::default(), Frames::default(), began);
    let mut states = Vec::new();
    for gap in gaps.iter().cycle() {
        at += Duration::from_micros(*gap);
        if at > began + Duration::from_secs(12) {
            break;
        }
        frames.came(at);
        near.frame(&frames);
        if near.is_due(at) {
            near.shown(at);
            assert!(!near.is_due(at), "the same one again");
            states.push(at);
        }
    }
    states.retain(|at| *at > began + Duration::from_secs(2));
    let pairs = states.iter().zip(states.iter().skip(1));
    pairs
        .map(|(one, next)| (*next - *one).as_secs_f64() * 1e3)
        .collect()
}

/// How many are shown a second, and the longest time between two, ms.
fn shown_of(gaps: &[u64]) -> (f64, f64) {
    let states = between_states(gaps);
    let longest = states.iter().copied().fold(0.0, f64::max);
    (states.len() as f64 / 10.0, longest)
}

#[test]
fn every_frame_is_shown_up_to_120_a_second_and_that_many_of_more() {
    for (frames, shown, longest_ms) in [
        (60_u32, 60.0, 16.7),
        (78, 78.0, 12.9),
        (90, 90.0, 11.2),
        (100, 100.0, 10.1),
        (120, 120.0, 8.4),
        // One is left out now and then, and never two in a row.
        (144, 122.0, 13.9),
        (200, 121.9, 10.1),
    ] {
        let gap = 1_000_000 / u64::from(frames);
        let (is, longest) = shown_of(&[gap]);
        assert!((is - shown).abs() < 0.3, "{is} of {frames}");
        assert!(longest <= longest_ms, "{longest} ms of {frames}");
    }
}

#[test]
fn a_frame_that_is_early_is_shown_too() {
    for (gaps, a_second) in [
        // 60 a second, up to 3 ms early or late, so that two are 10.7 to 22.7 ms apart.
        (&[19_667, 10_667, 22_667, 13_667, 13_667, 19_667][..], 60.0),
        // About 110 a second, some of them nearer together than the least time.
        (&[11_300, 5_400, 10_900, 8_800], 109.9),
        // 120 a second, a little unsteady: nothing is lost at the border.
        (&[7_333, 9_333, 8_000, 8_667], 120.0),
        (&[20_000], 50.0),
        (&[40_000], 25.0),
    ] {
        let (is, longest) = shown_of(gaps);
        let late = gaps.iter().max().map(|gap| *gap as f64 / 1e3);
        assert!((is - a_second).abs() < 0.3, "{is} of {gaps:?}");
        assert!(
            late.is_some_and(|late| longest <= late + 0.001),
            "{longest} ms of {gaps:?}"
        );
    }
}

#[test]
fn a_simulator_that_becomes_faster_or_slower_is_followed() {
    let (mut near, mut frames, mut at) = (Near::default(), Frames::default(), Instant::now());
    let mut go_on = |count: usize, gap: u64| {
        let frame = |_: &usize| {
            at += Duration::from_micros(gap);
            frames.came(at);
            near.frame(&frames);
            let due = near.is_due(at);
            if due {
                near.shown(at);
            }
            due
        };
        (0..count).filter(frame).count()
    };
    assert_eq!(go_on(300, 16_667), 300);
    // Until the mean is right a few more are left out or shown, and never for long.
    assert!((175..=230).contains(&go_on(300, 5_000)));
    let slower = go_on(300, 16_667);
    assert!((290..=300).contains(&slower), "{slower}");
}

#[test]
fn a_late_frame_is_waited_for_and_a_silence_is_not() {
    let (mut near, shown) = (Near::default(), Instant::now());
    near.shown(shown);
    let after = |millis| shown + Duration::from_millis(millis);
    // The host turns every 20 ms without a record, and has only the state before to show.
    for millis in [20, 40, 60, 80] {
        assert!(!near.is_due(after(millis)), "{millis}");
    }
    assert!(near.is_due(after(100)));
    near.frame(&Frames::default());
    assert!(near.is_due(after(1)), "and what comes is shown at once");
}
