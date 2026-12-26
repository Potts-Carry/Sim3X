//! Tells the log why the view of the ground ahead is not there.

#[cfg(test)]
mod tests;

use std::time::Duration;

use sim3x::unit::GroundView;
use tracing::warn;

/// How long something must last before it is told: after a jump the pictures come one by one, and
/// the log is not to be filled by them.
const LASTS: Duration = Duration::from_secs(2);

/// What is new about the view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum News {
    /// It is covered, for this reason.
    Covered(&'static str),
    /// It is back after so long.
    Back(Duration),
}

/// What the log was told of the view.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct GroundLog {
    /// Since when the view is covered.
    covered: Option<Duration>,
    /// Why it is, and since when for this reason.
    reason: Option<(&'static str, Duration)>,
    told: Option<&'static str>,
}

/// Why the `view` is covered, if it is.
const fn reason(view: GroundView) -> Option<&'static str> {
    let GroundView::Covered {
        lacks_heights,
        lacks_picture,
    } = view
    else {
        return None;
    };
    Some(match (lacks_heights, lacks_picture) {
        (true, true) => "neither the heights ahead nor the whole picture of the ground are there",
        (true, false) => "the heights ahead are not known",
        _ => "the picture of the ground is not whole",
    })
}

impl GroundLog {
    /// Writes down what is new about the `view` at `now`. A release build keeps nothing below a
    /// warning, and how long the view was away is asked of flights with that.
    pub(super) fn tell(&mut self, view: GroundView, now: Duration) {
        match self.news(view, now) {
            Some(News::Covered(reason)) => warn!(reason, "the ground ahead is not shown"),
            Some(News::Back(after)) => {
                warn!(
                    after_s = after.as_secs_f32(),
                    "the ground ahead is shown again"
                );
            }
            None => {}
        }
    }

    fn news(&mut self, view: GroundView, now: Duration) -> Option<News> {
        let Some(why) = reason(view) else {
            let before = std::mem::take(self);
            // A page without the view tells nothing of it.
            return (view == GroundView::Shown && before.told.is_some())
                .then(|| News::Back(now.saturating_sub(before.covered.unwrap_or(now))));
        };
        self.covered.get_or_insert(now);
        let since = match self.reason {
            Some((before, since)) if before == why => since,
            _ => now,
        };
        self.reason = Some((why, since));
        if self.told == Some(why) || now.saturating_sub(since) < LASTS {
            return None;
        }
        self.told = Some(why);
        Some(News::Covered(why))
    }
}
