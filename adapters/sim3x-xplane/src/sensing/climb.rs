//! The vertical speed, which X-Plane's altimeters do not tell.

/// It is that of the pressure altitude, smoothed over this long, seconds.
const OVER_S: f64 = 0.6;
/// A pressure altitude that changes faster than this was put there, feet per second.
const JUMP_FT_S: f64 = 1_000.0;

/// A pressure altitude, feet, and its rate, feet per second, a frame ago.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Climb(Option<[f64; 2]>);

impl Climb {
    /// The rate, feet per second, with the pressure altitude at `now_ft`, `dt_s` after the one
    /// before.
    pub(super) fn follow(&mut self, now_ft: f64, dt_s: f64) -> f64 {
        let mut rate = 0.0;
        if let Some([before_ft, before]) = self.0 {
            rate = before;
            let measured = (now_ft - before_ft) / dt_s;
            if dt_s > 0.0 {
                let jumped = measured.abs() > JUMP_FT_S;
                let step = (measured - before) * (dt_s / OVER_S).min(1.0);
                rate = if jumped { 0.0 } else { before + step };
            }
        }
        self.0 = Some([now_ft, rate]);
        rate
    }

    /// The pressure altitude, feet, and its rate if it has gone on at that for `dt_s`.
    pub(super) fn reckon(&mut self, dt_s: f64) -> Option<[f64; 2]> {
        let [altitude_ft, rate] = self.0?;
        self.0 = Some([altitude_ft + rate * dt_s, rate]);
        self.0
    }
}
