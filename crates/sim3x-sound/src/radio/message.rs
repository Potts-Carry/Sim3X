//! A message, and how far it has been said.

use sim3x_avionics::sensed::Word;

use crate::bank::{Bank, PAUSE, place_of};

/// Words a message has at most.
const LONGEST: usize = 128;
/// Seconds between two words, at the end of a sentence, and before a message begins again.
const GAP_S: f64 = 0.05;
const SENTENCE_S: f64 = 0.4;
const AGAIN_S: f64 = 2.0;

/// Words that are said over and over. It is small and has a fixed size, so that it can be
/// handed to an audio device's callback.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Message {
    /// The place of each word among all.
    words: [u8; LONGEST],
    long: usize,
}

impl Message {
    /// The first `LONGEST` of `words`; none when there are none.
    #[must_use]
    pub fn of(words: &[Word]) -> Option<Self> {
        let mut message = Self {
            words: [PAUSE; LONGEST],
            long: words.len().min(LONGEST),
        };
        for (place, word) in message.words.iter_mut().zip(words) {
            *place = place_of(*word);
        }
        (message.long > 0).then_some(message)
    }

    /// Samples from the beginning of the word at `index` to that of the next.
    fn lasts(&self, index: usize, bank: &Bank) -> usize {
        let samples = |seconds: f64| (seconds * f64::from(bank.rate_hz())) as usize;
        let word = self.words.get(index).copied().unwrap_or(PAUSE);
        let said = match word {
            PAUSE => samples(SENTENCE_S),
            word => bank.word(word).len() + samples(GAP_S),
        };
        let last = index + 1 >= self.long;
        // It must last, or saying it would never come to an end.
        said.max(1) + if last { samples(AGAIN_S) } else { 0 }
    }
}

/// A message at some place of it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Speech {
    pub(super) message: Message,
    word: usize,
    /// Samples since the word began.
    at: usize,
}

impl Speech {
    /// `message` as it is said `from_s` seconds after its beginning.
    pub(super) fn from(message: Message, from_s: f64, bank: &Bank) -> Self {
        let begun = Self {
            message,
            word: 0,
            at: 0,
        };
        begun.after((from_s.max(0.0) * f64::from(bank.rate_hz())) as u64, bank)
    }

    /// It `samples` later.
    pub(super) fn after(mut self, samples: u64, bank: &Bank) -> Self {
        let words = 0..self.message.long;
        let round: usize = words.map(|word| self.message.lasts(word, bank)).sum();
        let mut left = self.at as u64 + samples % (round.max(1) as u64);
        loop {
            let lasts = self.message.lasts(self.word, bank) as u64;
            if left < lasts {
                self.at = left as usize;
                return self;
            }
            left -= lasts;
            self.turn_to_next();
        }
    }

    /// Its next sample.
    pub(super) fn next(&mut self, bank: &Bank) -> f32 {
        let word = self.message.words.get(self.word).copied();
        let samples = word.map_or(&[][..], |word| bank.word(word));
        let sample = samples.get(self.at).copied().unwrap_or(0.0);
        self.at = self.at.wrapping_add(1);
        if self.at >= self.message.lasts(self.word, bank) {
            self.at = 0;
            self.turn_to_next();
        }
        sample
    }

    fn turn_to_next(&mut self) {
        self.word = (self.word + 1) % self.message.long.max(1);
    }
}
