//! Pictures of the screen from the devices, whose card is in the unit of whoever hosts them.

use std::collections::BTreeMap;

use sim_glass_link::Heard;
use tracing::warn;

use crate::{CrewAction, PicturePart};

/// How much of a picture is sent at a time, bytes. The link takes no more than four times this
/// at once.
const PART: usize = 64 << 10;
/// A picture that is larger is none of a screen, bytes.
const LARGEST: usize = 8 << 20;

/// What a device sends for the card of the unit: the picture `png` in parts, in their order.
pub fn parts(png: &[u8]) -> impl Iterator<Item = CrewAction> + '_ {
    let last = png.len().div_ceil(PART);
    (1..).zip(png.chunks(PART)).map(move |(number, part)| {
        CrewAction::Picture(PicturePart {
            goes_on: number < last,
            png: part.to_vec(),
        })
    })
}

/// The pictures that have come.
#[derive(Debug, Default)]
pub(super) struct Pictures {
    /// What the devices have sent of theirs.
    begun: BTreeMap<u32, Vec<u8>>,
    whole: Vec<Vec<u8>>,
    /// How many are on the card.
    kept: u32,
}

impl Pictures {
    /// Takes the part of a picture that was `heard`, and gives back anything else.
    pub(super) fn take(&mut self, heard: Heard<CrewAction>) -> Option<Heard<CrewAction>> {
        match heard {
            Heard::Action(station, CrewAction::Picture(part)) => {
                self.gather(station, part);
                None
            }
            Heard::Left(station) => {
                self.begun.remove(&station);
                Some(Heard::Left(station))
            }
            other => Some(other),
        }
    }

    fn gather(&mut self, station: u32, part: PicturePart) {
        let mut png = self.begun.remove(&station).unwrap_or_default();
        // One that is too large has no beginning any more, and is refused at its end.
        if png.len() + part.png.len() > LARGEST {
            warn!("a device sends a picture that is too large");
            png.clear();
        } else {
            png.extend(part.png);
        }
        if part.goes_on {
            self.begun.insert(station, png);
        } else {
            self.whole.push(png);
        }
    }

    /// Has `keep` put those that are whole on the card, and says whether it did with any.
    pub(super) fn keep(&mut self, mut keep: impl FnMut(&[u8]) -> bool) -> bool {
        let before = self.kept;
        for png in std::mem::take(&mut self.whole) {
            if keep(&png) {
                self.kept = self.kept.wrapping_add(1);
            }
        }
        self.kept != before
    }

    /// How many are on the card.
    pub(super) const fn kept(&self) -> u32 {
        self.kept
    }
}
