//! Which communication radios the pilot hears and talks on. X-Plane makes their sound. The
//! identification of a station and the marker beacon the panel sounds itself.

use sim3x_avionics::Suite;
use sim3x_avionics::suite::radios::{AudioSource, Heard};

use crate::wire::set;

/// X-Plane counts what can be talked on, and the first communication radio is this.
const FIRST: u8 = 6;
const TALK: &str = "sim/cockpit2/radios/actuators/audio_com_selection";
/// While this is set, X-Plane itself chooses what is listened to.
const BY_ITSELF: &str = "sim/cockpit2/radios/actuators/audio_selection_com_auto";
/// Whether each radio is listened to, and how loud it is.
const LISTEN: [[&str; 2]; 2] = [
    [
        "sim/cockpit2/radios/actuators/audio_selection_com1",
        "sim/cockpit2/radios/actuators/audio_volume_com1",
    ],
    [
        "sim/cockpit2/radios/actuators/audio_selection_com2",
        "sim/cockpit2/radios/actuators/audio_volume_com2",
    ],
];

/// The communication radios in the pilot's headset.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Audio {
    talks_on: Option<u8>,
    /// How loud each radio is, zero to one, if it is listened to.
    com: [Option<f32>; 2],
}

impl Audio {
    /// As the panel of `suite` has them.
    pub(super) fn of(suite: &Suite) -> Self {
        let [pilot, ..] = suite.audio_mix().headsets;
        let level = |radio| {
            let mut hears = pilot.hears.iter();
            let heard = hears.find(|heard| heard.source == AudioSource::Com(radio));
            heard.map(Heard::level)
        };
        Self {
            talks_on: pilot.talks_on,
            com: [level(0), level(1)],
        }
    }

    /// The datagrams that set X-Plane's audio panel alike. The radio that is talked on comes
    /// first, since X-Plane may choose with it what is listened to.
    pub(super) fn datagrams(self) -> impl Iterator<Item = Vec<u8>> {
        let talk = self.talks_on;
        let talk = talk.map(|radio| set(TALK, f32::from(FIRST.saturating_add(radio))));
        let listen = LISTEN.into_iter().zip(self.com);
        let listen = listen.flat_map(|([listened, volume], level)| {
            let chosen = set(listened, f32::from(u8::from(level.is_some())));
            [Some(chosen), level.map(|level| set(volume, level))]
        });
        [Some(set(BY_ITSELF, 0.0)), talk]
            .into_iter()
            .chain(listen)
            .flatten()
    }
}
