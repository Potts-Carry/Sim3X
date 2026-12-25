//! Where a record belongs in the simulator's run: whether it goes on from the one before.

#[cfg(test)]
mod tests;

use sim3x_avionics::earth::LatLon;

/// A record from further back than this did not come late, seconds: the clock was set back.
const LATEST_S: f64 = 1.0;
/// Nothing flies faster than this, nautical miles a second.
const FASTEST_NM_S: f64 = 0.4;
/// How far apart two places may be without the aircraft having been put there, nautical
/// miles, however short the time between them.
const APART_NM: f64 = 1.0;

/// How a record goes on from the one before.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Moment {
    /// There was none before.
    First,
    /// This many seconds have gone by.
    After(f64),
    /// The simulation stands still.
    Paused,
    /// It is older than the one before, and of no use any more.
    Late,
    /// It is of another flight: the simulator was started again, or the aircraft was put
    /// elsewhere.
    Elsewhere,
}

/// How far the simulator's run has come.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Course {
    last: Option<(f64, Option<LatLon>)>,
    /// The time of a record that seemed to be of a new run.
    doubted_s: Option<f64>,
}

impl Course {
    /// Judges the record made at the time `clock_s` of the simulation, with the aircraft
    /// `at` a place. `silent` is whether nothing had come for a while.
    pub(super) fn judge(&mut self, clock_s: f64, at: Option<LatLon>, silent: bool) -> Moment {
        let moment = self.moment(clock_s, at, silent);
        self.doubted_s = (moment == Moment::Late).then_some(clock_s);
        if moment != Moment::Late {
            self.last = Some((clock_s, at));
        }
        moment
    }

    fn moment(&self, clock_s: f64, at: Option<LatLon>, silent: bool) -> Moment {
        let Some((last_s, last_at)) = self.last else {
            return Moment::First;
        };
        let after_s = clock_s - last_s;
        if after_s < 0.0 {
            // One record from long ago may have lost its way. A second one that goes on from
            // it is of a run of its own.
            let goes_on = self.doubted_s.is_some_and(|doubted| clock_s >= doubted);
            let anew = silent || (goes_on && after_s < -LATEST_S);
            return if anew {
                Moment::Elsewhere
            } else {
                Moment::Late
            };
        }
        let farthest_nm = APART_NM + after_s * FASTEST_NM_S;
        let apart_nm = at.zip(last_at).map(|(at, last)| at.distance_nm(last));
        if apart_nm.is_some_and(|apart| apart > farthest_nm) {
            Moment::Elsewhere
        } else if after_s == 0.0 {
            Moment::Paused
        } else {
            Moment::After(after_s)
        }
    }
}
