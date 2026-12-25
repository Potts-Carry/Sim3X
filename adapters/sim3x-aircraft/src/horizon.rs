//! How far stations on the ground reach.

use sim3x_avionics::earth::LatLon;

/// Nautical miles to the radio horizon from a height of one foot; it grows with the root.
const HORIZON_NM: f64 = 1.23;
/// Height of an antenna above its airport, feet.
const MAST_FT: f64 = 80.0;

/// A station on the ground.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Mast {
    pub(crate) at: LatLon,
    /// Of the ground it stands on, feet above the sea.
    pub(crate) elevation_ft: f64,
}

impl Mast {
    /// How near an antenna at `at` and `altitude_ft` above the sea is, from one beside the
    /// station to zero where the Earth hides it.
    pub(crate) fn nearness(&self, at: LatLon, altitude_ft: f64) -> f64 {
        let above_ft = (altitude_ft - self.elevation_ft).max(0.0);
        let horizon_nm = HORIZON_NM * (above_ft.sqrt() + MAST_FT.sqrt());
        (1.0 - at.distance_nm(self.at) / horizon_nm).max(0.0)
    }
}

/// When what stands on the ground around the aircraft was last looked up.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Outlook(Option<(LatLon, f64)>);

impl Outlook {
    /// Nautical miles and seconds after which it is time to look again. The database may
    /// have been changed in the meantime.
    const AGAIN_NM: f64 = 5.0;
    const AGAIN_S: f64 = 30.0;

    /// Whether to look again from `at` at the time `now_s`; if so, that is done now.
    pub(crate) fn is_due(&mut self, at: LatLon, now_s: f64) -> bool {
        let old = |(from, then_s): (LatLon, f64)| {
            from.distance_nm(at) > Self::AGAIN_NM
                || !(0.0..Self::AGAIN_S).contains(&(now_s - then_s))
        };
        let due = self.0.is_none_or(old);
        if due {
            self.0 = Some((at, now_s));
        }
        due
    }
}
