//! The recorder of the audio panel: it keeps what was received last on the radio that is
//! talked on, and plays it once more.
//!
//! A message that is known by its words need not be kept as sound: where it was when it was
//! first heard and for how long say the same.

use super::message::Speech;
use crate::bank::Bank;
use crate::tone::timbre;

/// Seconds of reception that are kept.
const KEPT_S: u64 = 60;
/// Receptions that are kept at most.
const KEPT: usize = 8;
/// The two beeps that say there is nothing older: their pitch, their loudness, and the
/// seconds each of them and the silence between them take.
const BEEP_HZ: f64 = 880.0;
const BEEP_LOUD: f64 = 0.4;
const BEEP_S: f64 = 0.12;

/// Something that was received without a break.
#[derive(Debug, Clone, Copy)]
struct Reception {
    /// Where its message was when it began.
    from: Speech,
    /// Samples it has lasted.
    lasted: u64,
}

/// What the recorder does.
#[derive(Debug, Clone, Copy, Default)]
enum Playing {
    /// Nothing.
    #[default]
    Not,
    /// It plays the reception that is so many before the last.
    Reception {
        back: usize,
        speech: Speech,
        left: u64,
    },
    /// It says that there is nothing older; samples since then.
    Beeps(u64),
}

#[derive(Debug, Clone, Default)]
pub(super) struct Recorder {
    /// The last first.
    kept: [Option<Reception>; KEPT],
    /// The radio whose reception the first of them still is.
    receiving: Option<u8>,
    playing: Playing,
}

impl Recorder {
    /// What the radio receives is no longer the same.
    pub(super) fn interrupted(&mut self, radio: u8) {
        if self.receiving == Some(radio) {
            self.receiving = None;
        }
    }

    /// Records the next sample of what is `spoken` on the `radio` that is talked on.
    pub(super) fn follow(&mut self, radio: u8, spoken: Option<&Speech>) {
        let Some(speech) = spoken else {
            self.receiving = None;
            return;
        };
        if self.receiving != Some(radio) {
            self.receiving = Some(radio);
            self.kept.rotate_right(1);
            if let Some(first) = self.kept.first_mut() {
                *first = Some(Reception {
                    from: *speech,
                    lasted: 0,
                });
            }
            // What is being played is now one further back.
            if let Playing::Reception { back, .. } = &mut self.playing {
                *back = back.wrapping_add(1);
            }
        }
        if let Some(Some(last)) = self.kept.first_mut() {
            last.lasted = last.lasted.wrapping_add(1);
        }
    }

    /// Plays the last reception, or the one before that which is playing.
    pub(super) fn play(&mut self, bank: &Bank) {
        let back = match self.playing {
            Playing::Not | Playing::Beeps(_) => 0,
            Playing::Reception { back, .. } => back + 1,
        };
        self.playing = self
            .kept(back, bank)
            .map_or(Playing::Beeps(0), |(speech, left)| Playing::Reception {
                back,
                speech,
                left,
            });
    }

    /// What is still kept of the reception that is `back` before the last: where it begins
    /// and how long it is.
    fn kept(&self, back: usize, bank: &Bank) -> Option<(Speech, u64)> {
        let newer = self.kept.iter().take(back).flatten();
        let newer: u64 = newer.map(|reception| reception.lasted).sum();
        let room = (KEPT_S * u64::from(bank.rate_hz())).checked_sub(newer)?;
        let reception = (*self.kept.get(back)?)?;
        let left = reception.lasted.min(room);
        let speech = reception.from.after(reception.lasted - left, bank);
        (left > 0).then_some((speech, left))
    }

    /// The next sample it plays; none while it plays nothing.
    pub(super) fn next(&mut self, bank: &Bank) -> Option<f32> {
        match &mut self.playing {
            Playing::Not => None,
            Playing::Reception { speech, left, .. } => {
                let sample = speech.next(bank);
                *left -= 1;
                if *left == 0 {
                    self.playing = Playing::Not;
                }
                Some(sample)
            }
            Playing::Beeps(at) => {
                let rate = f64::from(bank.rate_hz());
                let second = *at as f64 / rate;
                *at = at.wrapping_add(1);
                let part = second / BEEP_S;
                if part >= 3.0 {
                    self.playing = Playing::Not;
                }
                // A beep, a silence and a beep, each swelling and fading.
                let within = part - libm::floor(part);
                let shape = (within.min(1.0 - within) * 20.0).min(1.0);
                let beeps = part < 1.0 || (2.0..3.0).contains(&part);
                let note = libm::fmod(second * BEEP_HZ, 1.0);
                let sound = BEEP_LOUD * shape * timbre(note, BEEP_HZ, rate);
                Some(if beeps { sound as f32 } else { 0.0 })
            }
        }
    }
}
