//! When the avionics step: fifty times a second, however fast the frames come.
//!
//! The records of a simulator come as fast as it draws. Whether something has held for a
//! time, and how fast it changes, is told by steps of one length. So a record brings as many
//! steps as fit in the time since the last one, or none, and the rest of that time counts for
//! the next.

#[cfg(test)]
mod tests;

use std::time::Duration;

use sim3x_avionics::sensed::Sensed;
use sim3x_avionics::step::{Clock, Pacer, Tick};
use sim3x_avionics::time::Time;

use super::Deck;
use crate::Equipment;

/// A step, and how long before the end of its frame it is, seconds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Step {
    pub(super) tick: Tick,
    pub(super) before_s: f64,
}

/// Cuts the frames into steps.
#[derive(Debug)]
pub(super) struct Pace {
    pacer: Pacer,
    clock: Clock,
    /// How far the frames have come.
    come: Time,
    /// When the last step was.
    last: Time,
    /// What is left of them below a microsecond.
    rest: Duration,
    /// The transponder began to answer in a frame that brought no step.
    replying: bool,
}

impl Default for Pace {
    fn default() -> Self {
        Self {
            pacer: Pacer::new(0),
            clock: Clock::new(),
            come: Time::START,
            last: Time::START,
            rest: Duration::ZERO,
            replying: false,
        }
    }
}

impl Pace {
    /// The avionics begin anew: nothing they know of was before their next step.
    pub(super) fn restart(&mut self) {
        self.clock = Clock::new();
        self.replying = false;
    }

    /// The steps of a frame that took `dt_s`.
    pub(super) fn frame(&mut self, dt_s: f64) -> impl Iterator<Item = Step> + '_ {
        let took = Duration::try_from_secs_f64(dt_s).unwrap_or_default();
        let took = took.saturating_add(self.rest);
        self.rest = Duration::from_nanos(u64::from(took.subsec_nanos() % 1_000));
        let took = took.saturating_sub(self.rest);
        self.come = self.come.after(took);
        let come = self.come;
        let (clock, last) = (&mut self.clock, &mut self.last);
        self.pacer.frame(took).filter_map(move |now| {
            let before = come.since(now).unwrap_or_default();
            let tick = clock.tick(now).ok()?;
            *last = now;
            Some(Step {
                tick,
                before_s: before.as_secs_f64(),
            })
        })
    }

    /// How far the frames have come since the last step, seconds.
    fn since_step_s(&self) -> f64 {
        let since = self.come.since(self.last).unwrap_or_default();
        since.as_secs_f64()
    }
}

impl<E: Equipment> Deck<E> {
    /// Has the avionics go through a frame of `dt_s` that ends now, with what is `sensed` at
    /// its end, and tells whether a step came in it. Without time they only look again, and it
    /// is no later for them than at their last step.
    ///
    /// For units that had power before the flight was heard of, more time has gone by than for
    /// this program.
    pub(super) fn go_through(&mut self, mut sensed: Sensed, dt_s: f64) -> bool {
        let before_s = self.alignment.map_or(0.0, |found| found.before_s());
        let database = self.database.as_ref();
        if dt_s <= 0.0 {
            let ago_s = self.pace.since_step_s();
            sensed.uptime_s = before_s + (self.uptime_s - ago_s).max(0.0);
            self.suite.step(sensed, 0.0, database);
            return true;
        }
        let replying = std::mem::take(&mut self.pace.replying) || sensed.units.replying;
        sensed.units.replying = replying;
        let mut has_stepped = false;
        for step in self.pace.frame(dt_s) {
            let sensed = Sensed {
                uptime_s: before_s + (self.uptime_s - step.before_s).max(0.0),
                ..sensed.clone()
            };
            self.suite.tick(sensed, &step.tick, database);
            has_stepped = true;
        }
        self.pace.replying = replying && !has_stepped;
        has_stepped
    }
}
