//! What is done about each thing that can come of a frame.

use super::*;

const WINDOW: [u32; 2] = [1_120, 880];

fn at(seconds: u64) -> Duration {
    Duration::from_secs(seconds)
}

fn refused() -> Result<FrameOutcome, DisplayError> {
    Err(RenderError::SurfaceValidation.into())
}

fn reported() -> RenderError {
    RenderError::Device {
        message: "invalid surface".to_owned(),
    }
}

#[test]
fn frames_go_on_after_one_that_was_shown_or_left_out() {
    let mut recovery = Recovery::default();
    for outcome in [FrameOutcome::Presented, FrameOutcome::Skipped] {
        assert!(recovery.drawn(Ok(outcome), None, at(1)).is_ok());
        assert_eq!(recovery.next(WINDOW, at(1)), Next::Draw, "{outcome:?}");
    }
}

#[test]
fn nothing_is_drawn_or_made_in_a_window_without_an_area() {
    let mut recovery = Recovery::default();
    for size in [[0, 0], [0, 880], [1_120, 0]] {
        assert_eq!(recovery.next(size, at(1)), Next::Rest, "{size:?}");
    }
    recovery.drawn(refused(), None, at(1)).unwrap();
    assert_eq!(recovery.next([0, 0], at(60)), Next::Rest);
    assert_eq!(recovery.next(WINDOW, at(60)), Next::Renew);
}

#[test]
fn a_surface_that_is_refused_is_made_anew_at_once() {
    let errors = [
        DisplayError::from(RenderError::SurfaceValidation),
        reported().into(),
        GlassViewError::from(reported()).into(),
    ];
    for error in errors {
        let mut recovery = Recovery::default();
        let what = error.to_string();
        assert!(recovery.drawn(Err(error), None, at(5)).is_ok(), "{what}");
        assert_eq!(recovery.next(WINDOW, at(5)), Next::Renew, "{what}");
        recovery.renewed(Ok(()), at(6));
        assert_eq!(recovery.next(WINDOW, at(6)), Next::Draw, "{what}");
    }
}

/// A lost device fails whatever is asked of it, and may say nothing at all.
#[test]
fn a_lost_device_is_replaced_whatever_came_of_the_frame() {
    let empty = GlassViewError::EmptyFrame {
        width: 0,
        height: 0,
    };
    for result in [Ok(FrameOutcome::Skipped), Err(DisplayError::from(empty))] {
        let mut recovery = Recovery::default();
        let lost = Some("lost".to_owned());
        assert!(recovery.drawn(result, lost, at(5)).is_ok());
        assert_eq!(recovery.next(WINDOW, at(5)), Next::Renew);
    }
}

#[test]
fn an_error_a_new_device_does_not_mend_still_ends_the_display() {
    let empty = GlassViewError::EmptyFrame {
        width: 0,
        height: 0,
    };
    let mut recovery = Recovery::default();
    let ended = recovery.drawn(Err(empty.into()), None, at(5));
    assert!(matches!(ended, Err(DisplayError::View(_))), "{ended:?}");
}

/// It never gives up: the driver may be back only after a while.
#[test]
fn the_pauses_grow_while_nothing_helps() {
    let mut recovery = Recovery::default();
    let mut now = at(5);
    recovery.drawn(refused(), None, now).unwrap();
    for pause in [0, 1, 2, 4, 8, 10, 10, 10] {
        let due = now + at(pause);
        let before = due.saturating_sub(Duration::from_millis(1));
        if pause > 0 {
            assert_eq!(recovery.next(WINDOW, before), Next::Rest, "{pause} s");
        }
        assert_eq!(recovery.next(WINDOW, due), Next::Renew, "{pause} s");
        now = due;
        recovery.renewed(Err(reported().into()), now);
    }
}

#[test]
fn only_steady_pictures_make_up_for_a_loss() {
    for (steady_s, next) in [(29, Next::Rest), (30, Next::Renew)] {
        let mut recovery = Recovery::default();
        recovery.drawn(refused(), None, at(5)).unwrap();
        recovery.renewed(Ok(()), at(5));
        let now = at(5 + steady_s);
        let shown = Ok(FrameOutcome::Presented);
        recovery.drawn(shown, None, now).unwrap();
        recovery.drawn(refused(), None, now).unwrap();
        assert_eq!(recovery.next(WINDOW, now), next, "{steady_s} s");
    }
}
