//! States for a display on this computer, by a clock of the tests' own.

use super::*;

/// How long after the last state each one is shown, ms, of `count` frames as far apart as
/// `gaps` has them in turn, µs. The first hundred frames are left out: how far apart they are
/// has to be known first.
fn between_states(count: usize, gaps: &[u64]) -> Vec<f64> {
    let (mut near, mut frames, mut at) = (Near::default(), Frames::default(), Instant::now());
    let mut states = Vec::new();
    for (frame, gap) in gaps.iter().cycle().take(count + 100).enumerate() {
        at += Duration::from_micros(*gap);
        frames.came(at);
        near.frame(&frames);
        if near.is_due(at) {
            near.shown(at);
            if frame >= 99 {
                states.push(at);
            }
        }
    }
    let pairs = states.iter().zip(states.iter().skip(1));
    pairs
        .map(|(one, next)| (*next - *one).as_secs_f64() * 1e3)
        .collect()
}

#[test]
fn every_frame_is_shown_of_sixty_a_second_and_fewer_also_when_it_is_early() {
    for gaps in [
        &[16_667][..],
        // Each up to 3 ms early or late, so that two are 10.7 to 22.7 ms apart.
        &[19_667, 10_667, 22_667, 13_667, 13_667, 19_667],
        // 75 a second.
        &[13_333],
        &[20_000],
        &[40_000],
    ] {
        assert_eq!(between_states(600, gaps).len(), 600, "{gaps:?}");
    }
}

#[test]
fn of_more_frames_than_a_display_is_to_draw_every_second_or_third_is_shown_evenly() {
    for (gap, one_of) in [(11_111, 2_u32), (10_000, 2), (6_944, 2), (4_762, 3)] {
        let states = between_states(1_200, &[gap]);
        let even = f64::from(one_of) * gap as f64 / 1e3;
        assert!(states.len() >= 1_200 / one_of as usize - 1, "{gap}");
        assert!(states.iter().all(|ms| (ms - even).abs() < 0.01), "{gap}");
    }
}

#[test]
fn nothing_goes_to_and_fro_at_the_border() {
    // 78 frames a second, a little unsteady.
    let unsteady = [12_300, 13_300, 12_500, 13_100];
    let (mut near, mut frames, mut at) = (Near::default(), Frames::default(), Instant::now());
    let mut go_on = |near: &mut Near, count: usize, gaps: &[u64]| {
        let (mut turned, before) = (0_u32, near.one_of);
        for gap in gaps.iter().cycle().take(count) {
            let was = near.one_of;
            at += Duration::from_micros(*gap);
            frames.came(at);
            near.frame(&frames);
            turned = turned.wrapping_add(u32::from(near.one_of != was));
        }
        (before, near.one_of, turned)
    };
    assert_eq!(go_on(&mut near, 600, &unsteady), (1, 1, 0));
    assert_eq!(go_on(&mut near, 200, &[10_000]), (1, 2, 1));
    assert_eq!(go_on(&mut near, 600, &unsteady), (2, 2, 0));
    assert_eq!(go_on(&mut near, 200, &[16_667]), (2, 1, 1));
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
