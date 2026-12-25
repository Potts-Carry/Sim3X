//! Frames of simulators, by a clock of the tests' own.

use super::*;

/// Frames that come one after the other.
struct Coming {
    frames: Frames,
    at: Instant,
    /// How often the way of counting changed.
    turned: u32,
}

impl Coming {
    fn new() -> Self {
        let at = Instant::now();
        let mut frames = Frames::default();
        frames.came(at);
        Self {
            frames,
            at,
            turned: 0,
        }
    }

    fn after(&mut self, micros: u64) {
        let before = self.frames.are_slow();
        self.at += Duration::from_micros(micros);
        self.frames.came(self.at);
        if self.frames.are_slow() != before {
            self.turned = self.turned.wrapping_add(1);
        }
    }

    /// `count` frames, one after the other as far apart as `gaps` has them in turn.
    fn go_on(&mut self, count: usize, gaps: &[u64]) {
        for gap in gaps.iter().cycle().take(count) {
            self.after(*gap);
        }
    }
}

#[test]
fn frames_of_x_plane_are_slow_and_sixty_a_second_are_not() {
    let mut sixty = Coming::new();
    // Up to 3 ms early or late.
    sixty.go_on(600, &[19_667, 10_667, 22_667, 13_667, 13_667, 19_667]);
    assert_eq!((sixty.frames.are_slow(), sixty.turned), (false, 0));
    for gaps in [&[19_000][..], &[21_000], &[19_000, 21_000, 20_000]] {
        let mut slower = Coming::new();
        slower.go_on(60, gaps);
        assert_eq!((slower.frames.are_slow(), slower.turned), (true, 1));
    }
}

#[test]
fn one_late_frame_does_not_make_sixty_slow() {
    for late in [25_000, 33_333, 50_000, 99_000] {
        let mut sixty = Coming::new();
        sixty.go_on(100, &[16_667]);
        sixty.after(late);
        sixty.go_on(100, &[16_667]);
        assert_eq!(sixty.turned, 0, "{late} us");
    }
}

#[test]
fn a_simulator_that_slows_to_45_and_recovers_is_followed_once_each_way() {
    let mut coming = Coming::new();
    coming.go_on(120, &[16_667]);
    assert!(!coming.frames.are_slow());
    coming.go_on(45, &[22_222]);
    assert_eq!((coming.frames.are_slow(), coming.turned), (true, 1));
    coming.go_on(120, &[16_667]);
    assert_eq!((coming.frames.are_slow(), coming.turned), (false, 2));
}

#[test]
fn nothing_goes_to_and_fro_between_the_borders() {
    // 57 frames a second, a little unsteady.
    let unsteady = [17_044, 18_044, 17_244, 17_844];
    let mut coming = Coming::new();
    coming.go_on(600, &unsteady);
    assert_eq!((coming.frames.are_slow(), coming.turned), (false, 0));
    coming.go_on(60, &[21_000]);
    coming.go_on(600, &unsteady);
    assert_eq!((coming.frames.are_slow(), coming.turned), (true, 1));
}

#[test]
fn a_standstill_and_a_pause_say_nothing_of_the_frames() {
    let mut coming = Coming::new();
    for _ in 0..50 {
        coming.go_on(3, &[16_667]);
        coming.after(2_000_000);
        coming.go_on(3, &[16_667]);
        // Too short to be taken for a standstill, were it not told.
        coming.frames.pause();
        coming.after(90_000);
    }
    assert_eq!(coming.frames.apart, OF_SIXTY);
    assert_eq!(coming.turned, 0);
}
