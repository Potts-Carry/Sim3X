use super::*;
use crate::Cause;

const LIMITS: LineLimits = LineLimits {
    broken_after_s: 1.0,
};
const FRESH: Line = Line::Healthy { quiet_for_s: 0.0 };

/// What becomes of `line` after one step in which its sender works.
fn after(mut line: Line, has_message: bool, step_s: f64) -> Line {
    line.follow(UnitState::Working, has_message, step_s, &LIMITS);
    line
}

#[test]
fn a_line_is_unknown_and_not_healthy_until_the_first_message() {
    let line = Line::default();
    assert_eq!(line, Line::Unknown);
    assert!(!line.is_healthy());
    assert_eq!(after(line, false, 1_000.0), Line::Unknown);
    assert_eq!(after(line, true, 0.0), FRESH);
}

#[test]
fn a_message_makes_a_broken_line_healthy_at_once() {
    let line = after(Line::Broken, true, 0.0);
    assert_eq!(line, FRESH);
    assert!(line.is_healthy());
}

#[test]
fn a_message_ends_the_silence_of_a_healthy_line() {
    let line = after(Line::Healthy { quiet_for_s: 0.75 }, true, 0.25);
    assert_eq!(line, FRESH);
}

#[test]
fn a_message_counts_however_long_the_step_was() {
    assert_eq!(after(FRESH, true, 1_000.0), FRESH);
}

#[test]
fn a_line_breaks_when_it_was_quiet_for_the_limit_and_not_before() {
    let line = after(Line::Healthy { quiet_for_s: 0.5 }, false, 0.25);
    assert_eq!(line, Line::Healthy { quiet_for_s: 0.75 });
    assert_eq!(after(line, false, 0.25), Line::Broken);
}

#[test]
fn a_broken_line_stays_broken_without_a_message() {
    for step_s in [0.0, 0.25, 1_000.0] {
        assert_eq!(after(Line::Broken, false, step_s), Line::Broken);
    }
    assert!(!Line::Broken.is_healthy());
}

#[test]
fn a_long_step_without_a_message_breaks_the_line() {
    assert_eq!(after(FRESH, false, 1_000.0), Line::Broken);
}

#[test]
fn a_line_that_may_not_be_quiet_breaks_in_the_first_step_without_a_message() {
    let limits = LineLimits {
        broken_after_s: 0.0,
    };
    let mut line = FRESH;
    line.follow(UnitState::Working, false, 0.0, &limits);
    assert_eq!(line, Line::Broken);
}

#[test]
fn a_sender_that_is_off_or_starting_is_not_heard() {
    let starting = UnitState::Starting { for_s: 1.0 };
    for sender in [UnitState::Silent, UnitState::OffByKey, starting] {
        let mut line = FRESH;
        line.follow(sender, true, 0.25, &LIMITS);
        assert_eq!(line, Line::Healthy { quiet_for_s: 0.25 }, "{sender:?}");
        line.follow(sender, true, 0.75, &LIMITS);
        assert_eq!(line, Line::Broken, "{sender:?}");
        line.follow(sender, true, 0.25, &LIMITS);
        assert_eq!(line, Line::Broken, "{sender:?}");
    }
}

#[test]
fn a_sender_that_failed_or_is_unknown_but_still_sends_is_heard() {
    let failed = [Cause::Fault, Cause::NotStarted].map(UnitState::Failed);
    for sender in failed.into_iter().chain([UnitState::Unknown]) {
        let mut line = Line::Broken;
        line.follow(sender, true, 0.25, &LIMITS);
        assert_eq!(line, FRESH, "{sender:?}");
    }
}

#[test]
fn a_step_of_no_length_or_of_none_that_can_be_known_adds_no_silence() {
    let line = Line::Healthy { quiet_for_s: 0.75 };
    for step_s in [0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(after(line, false, step_s), line, "{step_s}");
    }
}

#[test]
fn a_limit_that_is_not_finite_allows_no_silence() {
    for broken_after_s in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let mut line = FRESH;
        line.follow(
            UnitState::Working,
            false,
            0.0,
            &LineLimits { broken_after_s },
        );
        assert_eq!(line, Line::Broken, "{broken_after_s}");
    }
}
