//! How the attitude and heading reference finds its level.
//!
//! No simulator tells of that: the attitude it gives is there from the first moment. What the
//! real unit does with its first half minute is played here, for every simulator alike.

#[cfg(test)]
mod tests;

use sim3x_avionics::sensed::{Attitude, Sensed};

/// Seconds the reference takes to find its level after the power comes on.
const ALIGN_S: f64 = 30.0;
/// Seconds the reference is still settling when it has its attitude back.
const SETTLE_S: f64 = 10.0;
/// The steepest bank and pitch the reference finds its level in, degrees.
const LEVEL_DEG: [f64; 2] = [10.0, 5.0];

/// The alignment of the reference, and of that of the standby instrument.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Alignment {
    /// Seconds the power had been on before the avionics heard of the flight.
    before_s: f64,
    /// Seconds since the power came on.
    powered_s: f64,
    /// Seconds of these in which it found some of its level.
    levelled_s: f64,
    /// Seconds it still needs to settle after a failure.
    settling_s: f64,
}

impl Alignment {
    /// The alignment as the power comes on.
    pub(super) const fn powered_up() -> Self {
        Self {
            before_s: 0.0,
            powered_s: 0.0,
            levelled_s: 0.0,
            settling_s: 0.0,
        }
    }

    /// The alignment as the avionics first hear of a flight. An aircraft in the air has had its
    /// power for long: only this program began just now.
    pub(super) const fn found(on_ground: bool) -> Self {
        let before_s = if on_ground { 0.0 } else { ALIGN_S };
        Self {
            before_s,
            powered_s: before_s,
            levelled_s: before_s,
            settling_s: 0.0,
        }
    }

    /// Seconds the power had been on before the avionics heard of the flight. What the units test
    /// after power comes on was over by then too.
    pub(super) const fn before_s(&self) -> f64 {
        self.before_s
    }

    /// Takes from `sensed` the attitudes that are not found yet, `dt_s` after the last time, and
    /// says there how far the reference is.
    pub(super) fn step(&mut self, sensed: &mut Sensed, dt_s: f64) {
        self.powered_s += dt_s;
        (sensed.attitude, sensed.aligning) = self.reference(sensed.attitude, dt_s);
        // The standby has less to find, and does so in any attitude.
        if self.powered_s < ALIGN_S
            && let Some(standby) = &mut sensed.standby
        {
            standby.attitude = None;
        }
    }

    /// What the reference gives of the attitude it `measured`, and the share of its alignment
    /// that is done while it has not ended.
    fn reference(
        &mut self,
        measured: Option<Attitude>,
        dt_s: f64,
    ) -> (Option<Attitude>, Option<f64>) {
        let begins = self.levelled_s < ALIGN_S;
        let Some(attitude) = measured else {
            self.settling_s = SETTLE_S;
            return (None, begins.then(|| self.levelled()));
        };
        if begins {
            self.settling_s = 0.0;
            let [bank, pitch] = LEVEL_DEG;
            if attitude.roll_deg.abs() <= bank && attitude.pitch_deg.abs() <= pitch {
                self.levelled_s += dt_s;
            }
            return (None, Some(self.levelled()));
        }
        self.settling_s = (self.settling_s - dt_s).max(0.0);
        let settles = self.settling_s > 0.0;
        let settled = settles.then_some(1.0 - self.settling_s / SETTLE_S);
        (Some(attitude), settled)
    }

    /// The share of finding its level that is done.
    fn levelled(&self) -> f64 {
        (self.levelled_s / ALIGN_S).min(1.0)
    }
}
