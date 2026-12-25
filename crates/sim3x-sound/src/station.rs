//! The identification of a navigation station: its letters in Morse code, over and over.

use libm::fmod;
use sim3x_avionics::morse;

use crate::held::Sounder;

/// Letters an identifier has at most.
const LETTERS: usize = 5;
/// The pitch stations are identified in, hertz.
const HZ: f64 = 1_020.0;
/// How long a dot is, seconds: ten words a minute.
const DOT_S: f64 = 0.12;
/// A dash, and the pause between two letters, in dots.
const DASH: f64 = 3.0;
/// Seconds from one identification to the next, as of ranges and localizers.
const EVERY_S: f64 = 10.0;
/// How loud it is at full volume beside a voice that is heard alone.
const LOUD: f64 = 0.3;

/// A station whose identification is listened to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Station {
    /// Its letters; what is no letter and no figure sends nothing.
    letters: [u8; LETTERS],
    /// From zero to one.
    volume: f32,
}

impl Station {
    /// The station called `ident`, as loud as the receiver's `volume` from zero to one.
    #[must_use]
    pub fn new(ident: &str, volume: f32) -> Self {
        let mut letters = [0; LETTERS];
        for (place, letter) in letters.iter_mut().zip(ident.bytes()) {
            *place = letter;
        }
        Self { letters, volume }
    }

    /// Whether the key is down `at_s` seconds after the identification began.
    fn is_keyed(&self, at_s: f64) -> bool {
        let at = at_s / DOT_S;
        let mut from = 0.0;
        for letter in self.letters {
            let code = morse::code(char::from(letter));
            for part in code.bytes() {
                let long = if part == b'-' { DASH } else { 1.0 };
                if at < from + long {
                    return at >= from;
                }
                from += long + 1.0;
            }
            // The pause after its last part belongs to that after the letter.
            if !code.is_empty() {
                from += DASH - 1.0;
            }
        }
        false
    }
}

/// Makes the samples of a station's identification.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Keyer {
    sounder: Sounder,
    /// The letters it sends.
    sent: [u8; LETTERS],
    /// Seconds since the identification began.
    at_s: f64,
}

impl Keyer {
    /// The next sample at `rate` of the identification of `station`.
    pub(crate) fn next(&mut self, station: Option<Station>, rate: f64) -> f64 {
        let letters = station.map_or([0; LETTERS], |station| station.letters);
        if self.sent != letters {
            self.sent = letters;
            self.at_s = 0.0;
        }
        let key = station.map(|station| {
            let keyed = station.is_keyed(self.at_s);
            let loud = LOUD * f64::from(station.volume.clamp(0.0, 1.0));
            (HZ, if keyed { loud } else { 0.0 })
        });
        self.at_s = fmod(self.at_s + 1.0 / rate, EVERY_S);
        self.sounder.follow(key, rate)
    }
}
