//! Sounds, and all of them made ready.

use alloc::vec::Vec;

use sim3x_avionics::sensed::{Saying, Word};
use sim3x_avionics::suite::alerts::Sound;

use crate::{tone, voice};

/// Every sound there is.
pub(crate) const ALL: [Sound; 23] = [
    Sound::TerrainPullUp,
    Sound::TerrainTwicePullUp,
    Sound::ObstaclePullUp,
    Sound::ObstacleTwicePullUp,
    Sound::SinkRatePullUp,
    Sound::PullUp,
    Sound::CautionTerrain,
    Sound::CautionTerrainAhead,
    Sound::CautionObstacle,
    Sound::CautionObstacleAhead,
    Sound::CautionSinkRate,
    Sound::Airspeed,
    Sound::Traffic,
    Sound::TrafficLost,
    Sound::Minimums,
    Sound::FiveHundred,
    Sound::VerticalTrack,
    Sound::EngagingAutopilot,
    Sound::Disconnect,
    Sound::YawDamper,
    Sound::Altitude,
    Sound::Warning,
    Sound::Chime,
];

/// Everything that is said in broadcasts beside figures and letters.
const SAYINGS: [Saying; 30] = [
    Saying::Airport,
    Saying::Information,
    Saying::AutomatedObservation,
    Saying::Wind,
    Saying::Variable,
    Saying::At,
    Saying::Gusting,
    Saying::Calm,
    Saying::Visibility,
    Saying::LessThan,
    Saying::OneHalf,
    Saying::OneQuarter,
    Saying::ThreeQuarters,
    Saying::Rain,
    Saying::Snow,
    Saying::Few,
    Saying::Scattered,
    Saying::Ceiling,
    Saying::SkyClear,
    Saying::Hundred,
    Saying::Thousand,
    Saying::Temperature,
    Saying::DewPoint,
    Saying::Minus,
    Saying::Altimeter,
    Saying::RunwayInUse,
    Saying::Left,
    Saying::Center,
    Saying::Right,
    Saying::AdviseYouHave,
];

/// Every word of the broadcasts.
pub(crate) fn words() -> impl Iterator<Item = Word> {
    let digits = (0..10).map(Word::Digit);
    let letters = ('A'..='Z').map(Word::Letter);
    digits
        .chain(letters)
        .chain(SAYINGS.into_iter().map(Word::Saying))
}

/// The place of a pause, which is not among [`words`].
pub(crate) const PAUSE: u8 = u8::MAX;

/// Where `word` is among [`words`]. What is not among them is a pause.
pub(crate) const fn place_of(word: Word) -> u8 {
    match word {
        Word::Digit(digit @ 0..=9) => digit,
        Word::Letter(letter @ 'A'..='Z') => 10 + (letter as u8 - b'A'),
        Word::Saying(saying) => 10 + 26 + saying as u8,
        Word::Digit(_) | Word::Letter(_) | Word::Pause => PAUSE,
    }
}

/// The samples of `sound` at `rate_hz`, between minus one and one. They are the same every
/// time.
#[must_use]
pub fn render(sound: Sound, rate_hz: u32) -> Vec<f32> {
    let notes = match sound {
        Sound::Altitude => tone::ALTITUDE,
        Sound::Disconnect => tone::DISCONNECT,
        Sound::YawDamper => tone::YAW_DAMPER,
        Sound::Chime => tone::CHIME,
        Sound::Warning => tone::WARNING,
        spoken => return voice::say(&voice::SPEAKER, voice::phrase(spoken), rate_hz),
    };
    tone::render(notes, rate_hz)
}

/// Sounds made ready at one rate, so that a device's callback only has to copy them.
#[derive(Debug, Clone)]
pub struct Bank {
    rate_hz: u32,
    sounds: Vec<(Sound, Vec<f32>)>,
    /// The words of broadcasts in the order of [`words`].
    words: Vec<Vec<f32>>,
}

impl Bank {
    /// A bank with nothing in it yet.
    #[must_use]
    pub const fn empty(rate_hz: u32) -> Self {
        Self {
            rate_hz,
            sounds: Vec::new(),
            words: Vec::new(),
        }
    }

    /// Every sound at `rate_hz`.
    #[must_use]
    pub fn full(rate_hz: u32) -> Self {
        let mut bank = Self::empty(rate_hz);
        while bank.make_next() {}
        bank
    }

    /// Makes the next sound that is not in it, the most urgent first and the words of
    /// broadcasts last. False once all are.
    pub fn make_next(&mut self) -> bool {
        if let Some(sound) = ALL.get(self.sounds.len()) {
            self.sounds.push((*sound, render(*sound, self.rate_hz)));
            return true;
        }
        let next = words().nth(self.words.len());
        let made = next.map(|word| voice::broadcast(word, self.rate_hz));
        self.words.extend(made);
        next.is_some()
    }

    /// The samples a second it was made for.
    #[must_use]
    pub const fn rate_hz(&self) -> u32 {
        self.rate_hz
    }

    pub(crate) fn sample(&self, sound: Sound, at: usize) -> Option<f32> {
        let (_, samples) = self.sounds.iter().find(|(held, _)| *held == sound)?;
        samples.get(at).copied()
    }

    /// The samples of the word of a broadcast at `place`; none of a pause.
    pub(crate) fn word(&self, place: u8) -> &[f32] {
        let word = self.words.get(usize::from(place));
        word.map_or(&[], Vec::as_slice)
    }
}
