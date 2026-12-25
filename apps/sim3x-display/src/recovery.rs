//! What follows a frame that could not be shown.
//!
//! A window that is put away has no area to draw on. A system that stands still for a second
//! can take the graphics device with it, and all that was made on it. Neither is a reason to
//! leave a crew without its display.

#[cfg(test)]
mod tests;

use std::time::Duration;

use sim_glass_view::GlassViewError;
use sim_render::{FrameOutcome, RenderError};
use tracing::{info, warn};

use crate::error::DisplayError;

/// Pictures for this long make up for the losses before.
const STEADY: Duration = Duration::from_secs(30);
/// The longest pause between two attempts to begin anew.
const LONGEST: Duration = Duration::from_secs(10);

/// What to do about the frame that is due.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Next {
    /// Draw it.
    Draw,
    /// Leave it out, and ask again for the one after it.
    Rest,
    /// Make all that is on the graphics device anew, and draw it then.
    Renew,
}

/// Decides how the display goes on after the graphics device or the surface is lost.
#[derive(Debug, Default)]
pub(crate) struct Recovery {
    /// When to begin anew, while nothing can be drawn before that.
    renew_at: Option<Duration>,
    /// Attempts to begin anew since the pictures were last steady.
    attempts: u32,
    /// When it last began anew.
    renewed_at: Duration,
}

/// Whether a window of this size, pixels, can show anything. One that is put away has none.
pub(crate) const fn has_area([width, height]: [u32; 2]) -> bool {
    width > 0 && height > 0
}

impl Recovery {
    /// What to do about the frame that is due `now` in a window of `size` pixels.
    pub(crate) fn next(&self, size: [u32; 2], now: Duration) -> Next {
        match self.renew_at {
            _ if !has_area(size) => Next::Rest,
            None => Next::Draw,
            Some(at) if at <= now => Next::Renew,
            Some(_) => Next::Rest,
        }
    }

    /// Takes what came of beginning anew.
    pub(crate) fn renewed(&mut self, result: Result<(), DisplayError>, now: Duration) {
        match result {
            Ok(()) => {
                info!("the display was made anew");
                self.renew_at = None;
                self.renewed_at = now;
            }
            Err(error) => self.begin_anew(&error, now),
        }
    }

    /// Takes what came of drawing a frame, and why the device was lost if it was.
    ///
    /// # Errors
    ///
    /// The frame's own, when a new device would not help.
    pub(crate) fn drawn(
        &mut self,
        result: Result<FrameOutcome, DisplayError>,
        lost: Option<String>,
        now: Duration,
    ) -> Result<(), DisplayError> {
        if let Some(message) = lost {
            // Whatever else went wrong did so because of this.
            let error = DisplayError::from(RenderError::Device { message });
            self.begin_anew(&error, now);
            return Ok(());
        }
        match result {
            Ok(FrameOutcome::Presented) => {
                if now.saturating_sub(self.renewed_at) >= STEADY {
                    self.attempts = 0;
                }
                Ok(())
            }
            Ok(FrameOutcome::Skipped) => Ok(()),
            Err(error) if is_of_device(&error) => {
                self.begin_anew(&error, now);
                Ok(())
            }
            Err(error) => Err(error),
        }
    }

    /// Plans to begin anew: at once the first time, and after longer pauses while that does
    /// not last.
    fn begin_anew(&mut self, why: &DisplayError, now: Duration) {
        let pause = match self.attempts.checked_sub(1) {
            None => Duration::ZERO,
            Some(before) => Duration::from_secs(1)
                .saturating_mul(2_u32.saturating_pow(before))
                .min(LONGEST),
        };
        warn!(
            error = why as &dyn std::error::Error,
            ?pause,
            "the display is made anew"
        );
        self.attempts = self.attempts.saturating_add(1);
        self.renew_at = Some(now.saturating_add(pause));
    }
}

/// Whether the graphics device or the surface failed, and not what was to be drawn.
const fn is_of_device(error: &DisplayError) -> bool {
    matches!(
        error,
        DisplayError::Gpu(RenderError::SurfaceValidation | RenderError::Device { .. })
            | DisplayError::View(GlassViewError::Render(
                RenderError::SurfaceValidation | RenderError::Device { .. }
            ))
    )
}
