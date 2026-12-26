//! When the panel is heard.
//!
//! Simulate speaks for the panel it shows, and a tablet stands beside it: were both heard, every
//! alert would come twice. So a window or a tablet is heard only while it flies its own
//! demonstration. The display that draws for a simulator's cockpit is the one display of that
//! aircraft, and nobody else speaks for it: it is heard as long as a cockpit shows it.
//! [`SOUND_ENV`] may say otherwise for both, but on one computer the cockpit's display has the
//! [floor](floor::Floor).

mod floor;
#[cfg(test)]
mod tests;

use std::path::Path;

use sim3x_speaker::Speaker;
use tracing::warn;

use crate::session::{Heard, Whose};
use floor::Floor;
pub(crate) use floor::Stand;

/// Environment variable that says when the display is heard, and how loud: `off` for never,
/// `on` or a percentage for a simulator's panel too.
const SOUND_ENV: &str = "SIM3X_DISPLAY_SOUND";

/// How loud the panel is, from zero to one, by whose it is.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Loudness {
    demonstration: f32,
    simulator: f32,
}

impl Loudness {
    /// How loud it is at `stand` when nobody says anything.
    const fn at(stand: Stand) -> Self {
        Self {
            demonstration: 1.0,
            simulator: match stand {
                Stand::Window => 0.0,
                Stand::Cockpit => 1.0,
            },
        }
    }

    /// What a person `wrote` for the display at `stand`, if it means anything.
    fn written(wrote: &str, stand: Stand) -> Option<Self> {
        let both = |loud| Self {
            demonstration: loud,
            simulator: loud,
        };
        match wrote.trim() {
            "" => Some(Self::at(stand)),
            "off" => Some(both(0.0)),
            "on" => Some(both(1.0)),
            percent => {
                let percent: f32 = percent.trim_end_matches('%').parse().ok()?;
                (0.0..=100.0)
                    .contains(&percent)
                    .then(|| both(percent / 100.0))
            }
        }
    }

    const fn of(self, whose: Whose) -> f32 {
        match whose {
            Whose::Demonstration => self.demonstration,
            Whose::Simulator => self.simulator,
        }
    }
}

/// The voice of the panel.
pub(crate) struct Sound {
    speaker: Speaker,
    loudness: Loudness,
    floor: Floor,
}

impl Sound {
    /// The voice of the display at `stand`. `folder` is the same for all displays of this user.
    pub(crate) fn new(stand: Stand, folder: &Path) -> Self {
        let wrote = std::env::var(SOUND_ENV).unwrap_or_default();
        let loudness = Loudness::written(&wrote, stand).unwrap_or_else(|| {
            warn!(wrote, "{SOUND_ENV} is neither off, on nor a percentage");
            Loudness::at(stand)
        });
        Self {
            speaker: Speaker::new(),
            loudness,
            floor: Floor::new(stand, folder),
        }
    }

    /// Plays what the avionics that are `heard` give to hear, once for every frame, and is
    /// silent while there are none.
    pub(crate) fn follow(&mut self, heard: Option<Heard<'_>>) {
        let loud = self.loud(heard.as_ref().map(|heard| heard.whose));
        match heard.filter(|_| loud > 0.0) {
            Some(heard) => self.speaker.hear(heard.number, heard.suite, loud),
            None => self.speaker.rest(),
        }
    }

    /// How loud the avionics of `whose` are to be now.
    fn loud(&mut self, whose: Option<Whose>) -> f32 {
        let loud = whose.map_or(0.0, |whose| self.loudness.of(whose));
        if self.floor.is_ours(loud > 0.0) {
            loud
        } else {
            0.0
        }
    }

    /// Falls silent, as when the display is put away.
    pub(crate) fn rest(&mut self) {
        self.follow(None);
    }
}
