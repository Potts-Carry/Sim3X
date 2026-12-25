//! The noise of a radio whose squelch is open while nobody is received.

use core::f64::consts::TAU;

/// The band a voice radio lets through, hertz.
const BAND_HZ: [f64; 2] = [300.0, 3_000.0];
/// How loud it is at full volume beside a voice that is heard alone.
const LOUD: f64 = 0.35;
/// Seconds it takes to come and to go.
const EDGE_S: f64 = 0.01;
/// Any number but zero, which the generator never leaves.
const SEED: u32 = 0x9e37_79b9;

/// Lets through what a voice radio does.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Band {
    /// What is below each end of the band.
    below: [f64; 2],
}

impl Band {
    /// The next sample at `rate` that comes out of it.
    pub(crate) fn next(&mut self, sample: f64, rate: f64) -> f64 {
        for (below, hz) in self.below.iter_mut().zip(BAND_HZ) {
            *below += (sample - *below) * (TAU * hz / rate).min(1.0);
        }
        let [under, within] = self.below;
        within - under
    }
}

/// Makes the samples of the noise.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Hiss {
    /// The state of the generator.
    random: u32,
    band: Band,
    /// How loud it is now, which follows the volume.
    loud: f64,
}

impl Default for Hiss {
    fn default() -> Self {
        Self {
            random: SEED,
            band: Band::default(),
            loud: 0.0,
        }
    }
}

impl Hiss {
    /// The next sample at `rate`, as loud as the radio's `volume` from zero to one.
    pub(crate) fn next(&mut self, volume: f32, rate: f64) -> f64 {
        let aim = LOUD * f64::from(volume.clamp(0.0, 1.0));
        if aim <= 0.0 && self.loud <= 0.0 {
            return 0.0;
        }
        let step = LOUD / (EDGE_S * rate);
        self.loud += (aim - self.loud).clamp(-step, step);
        let white = self.white();
        self.loud * self.band.next(white, rate)
    }

    /// The next number of a noise that has every pitch, from minus one to one. It is the
    /// same noise every time (Marsaglia's xorshift generator).
    fn white(&mut self) -> f64 {
        self.random ^= self.random << 13;
        self.random ^= self.random >> 17;
        self.random ^= self.random << 5;
        f64::from(self.random) / f64::from(u32::MAX) * 2.0 - 1.0
    }
}
