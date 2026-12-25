//! The push of envelope protection.

use sim3x_avionics::sensed::Sensed;
use sim3x_avionics::suite::afcs::{EnvelopePush, Push};

use crate::Gains;
use crate::law::Step;

/// The servos while envelope protection pushes against the pilot's hand. They take a part of
/// each control that grows with how far the limit is exceeded, and the hand keeps the rest.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Protection {
    gains: Gains,
    /// The bank and the pitch a step ago, while they push.
    before: Option<[f64; 2]>,
    /// What has added up with time.
    held: [f64; 2],
}

impl Protection {
    /// Servos that do not push yet.
    #[must_use]
    pub const fn new(gains: Gains) -> Self {
        Self {
            gains,
            before: None,
            held: [0.0; 2],
        }
    }

    /// What is to be added to the ailerons and the elevator for `dt_s`, right and nose up
    /// positive, as the avionics that read `sensed` have `asked`. Gives nothing while there is
    /// no push.
    pub fn push(&mut self, asked: &EnvelopePush, sensed: &Sensed, dt_s: f64) -> Option<[f64; 2]> {
        let step = Step::of(sensed, self.before, &self.gains, dt_s);
        let Some(step) = step.filter(|_| asked.active()) else {
            *self = Self::new(self.gains);
            return None;
        };
        let asked = [asked.roll, asked.pitch];
        let most = asked.map(|push| push.as_ref().map_or(0.0, Push::share));
        let [roll, pitch] = asked.map(|push| push.map(|push| push.toward_deg));
        let [is_roll, is_pitch] = step.is;
        let to = [roll.unwrap_or(is_roll), pitch.unwrap_or(is_pitch)];
        self.before = Some(step.is);
        Some(step.toward(to, &self.gains, &mut self.held, most))
    }
}
