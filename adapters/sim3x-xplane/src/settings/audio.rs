//! Which communication radios the pilots hear and talk on. X-Plane makes their sound, and has an
//! audio panel for each of the two. The identification of a station and the marker beacon the
//! panel sounds itself.

use sim3x_avionics::Suite;
use sim3x_avionics::suite::radios::{AudioSource, Headset, Heard};

use crate::wire::set;

/// X-Plane counts what can be talked on, and the first communication radio is this.
const FIRST: u8 = 6;

/// The datarefs of one of X-Plane's audio panels.
#[derive(Debug, PartialEq)]
struct Panel {
    talk: &'static str,
    /// While this is set, X-Plane itself chooses what is listened to.
    by_itself: &'static str,
    /// Whether each radio is listened to, and how loud it is.
    listen: [[&'static str; 2]; 2],
}

const PILOTS: Panel = Panel {
    talk: "sim/cockpit2/radios/actuators/audio_com_selection",
    by_itself: "sim/cockpit2/radios/actuators/audio_selection_com_auto",
    listen: [
        [
            "sim/cockpit2/radios/actuators/audio_selection_com1",
            "sim/cockpit2/radios/actuators/audio_volume_com1",
        ],
        [
            "sim/cockpit2/radios/actuators/audio_selection_com2",
            "sim/cockpit2/radios/actuators/audio_volume_com2",
        ],
    ],
};
const COPILOTS: Panel = Panel {
    talk: "sim/cockpit2/radios/actuators/audio_com_selection_man_copilot",
    by_itself: "sim/cockpit2/radios/actuators/audio_selection_com_auto_copilot",
    listen: [
        [
            "sim/cockpit2/radios/actuators/audio_selection_com1_copilot",
            "sim/cockpit2/radios/actuators/audio_volume_com1_copilot",
        ],
        [
            "sim/cockpit2/radios/actuators/audio_selection_com2_copilot",
            "sim/cockpit2/radios/actuators/audio_volume_com2_copilot",
        ],
    ],
};

/// The communication radios in the headsets of the pilot and the copilot.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Audio([Ears; 2]);

impl Audio {
    /// As the panel of `suite` has them.
    pub(super) fn of(suite: &Suite) -> Self {
        let [pilot, copilot, _] = suite.audio_mix().headsets;
        Self([Ears::of(&pilot), Ears::of(&copilot)])
    }

    /// The datagrams that set X-Plane's audio panels alike.
    pub(super) fn datagrams(self) -> impl Iterator<Item = Vec<u8>> {
        let panels = [PILOTS, COPILOTS].into_iter().zip(self.0);
        panels.flat_map(|(panel, ears)| ears.datagrams(panel))
    }
}

/// The communication radios in one headset.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Ears {
    talks_on: Option<u8>,
    /// How loud each radio is, zero to one, if it is listened to.
    com: [Option<f32>; 2],
}

impl Ears {
    fn of(headset: &Headset) -> Self {
        let level = |radio| {
            let mut hears = headset.hears.iter();
            let heard = hears.find(|heard| heard.source == AudioSource::Com(radio));
            heard.map(Heard::level)
        };
        Self {
            talks_on: headset.talks_on,
            com: [level(0), level(1)],
        }
    }

    /// Those that set `panel` alike. The radio that is talked on comes first, since X-Plane may
    /// choose with it what is listened to.
    fn datagrams(self, panel: Panel) -> impl Iterator<Item = Vec<u8>> {
        let talk = self.talks_on;
        let talk = talk.map(|radio| set(panel.talk, f32::from(FIRST.saturating_add(radio))));
        let listen = panel.listen.into_iter().zip(self.com);
        let listen = listen.flat_map(|([listened, volume], level)| {
            let chosen = set(listened, f32::from(u8::from(level.is_some())));
            [Some(chosen), level.map(|level| set(volume, level))]
        });
        [Some(set(panel.by_itself, 0.0)), talk]
            .into_iter()
            .chain(listen)
            .flatten()
    }
}
