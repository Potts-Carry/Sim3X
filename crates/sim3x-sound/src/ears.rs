//! Where a sound seems to come from: it reaches the far ear later and duller.

use core::f64::consts::TAU;

/// Radius of a head, metres, and the speed of sound, metres a second.
const HEAD_M: f64 = 0.0875;
const SOUND_M_S: f64 = 343.0;
/// Samples a sound can be late at the far ear, enough for any direction at any usual rate.
const LATEST: usize = 128;
/// What the far ear hears less of straight from the side, as a part of the whole.
const SHADE: f64 = 0.45;
/// Above this the head shades the far ear, hertz.
const DULL_HZ: f64 = 1_800.0;

/// Places a sound beside the head.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Ears {
    past: [f64; LATEST],
    at: usize,
    /// What the far ear has of the sound's lower part.
    low: f64,
}

impl Default for Ears {
    fn default() -> Self {
        Self {
            past: [0.0; LATEST],
            at: 0,
            low: 0.0,
        }
    }
}

impl Ears {
    /// `sample` at the left and at the right ear as it comes from `from_deg` right of
    /// straight ahead; the same at both without a direction.
    pub(crate) fn place(&mut self, sample: f64, from_deg: Option<f32>, rate: f64) -> [f64; 2] {
        if let Some(now) = self.past.get_mut(self.at) {
            *now = sample;
        }
        let from = f64::from(from_deg.unwrap_or(0.0)).to_radians();
        // Behind the head is as far to the side as before it.
        let side = libm::asin(libm::sin(from));
        let aside = libm::fabs(side);
        let late_s = HEAD_M / SOUND_M_S * (aside + libm::sin(aside));
        let late = (libm::round(late_s * rate) as usize).min(LATEST - 1);
        let then = (self.at + LATEST - late) % LATEST;
        self.at = (self.at + 1) % LATEST;
        let far = self.past.get(then).copied().unwrap_or(0.0);
        self.low += (far - self.low) * (TAU * DULL_HZ / rate).min(1.0);
        let shade = libm::sin(aside);
        let far = far + (self.low - far) * shade;
        let far = far * (1.0 - SHADE * shade);
        if side >= 0.0 {
            [far, sample]
        } else {
            [sample, far]
        }
    }
}
