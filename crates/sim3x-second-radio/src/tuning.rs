//! What the receivers of the unit have to listen to.

use sim3x_lines::{ComChannel, NavChannel};

use crate::radio::SecondRadio;
use crate::speech::Squelch;

/// What the receivers listen to. A host asks for it after every action, so that they are on
/// the new channel in the same step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tuning {
    /// The active channel for speech.
    pub com: ComChannel,
    /// The standby for speech, while that is listened to as well (RCM-022).
    pub com_standby: Option<ComChannel>,
    /// How the receiver for speech tells a signal from noise.
    pub squelch: Squelch,
    /// The active channel for navigation.
    pub nav: NavChannel,
    /// The standby for navigation, while that is listened to as well (RNV-018).
    pub nav_standby: Option<NavChannel>,
    /// The channel for a unit that measures distances, if one is tuned along.
    pub distance: Option<NavChannel>,
}

impl SecondRadio {
    /// What its receivers listen to. Nothing without power.
    pub fn tuning(&self) -> Option<Tuning> {
        let (com, nav) = (self.memory.com.channels, self.memory.nav.channels);
        self.is_working().then(|| Tuning {
            com: com.active,
            com_standby: self.session.com_monitoring.then_some(com.standby),
            squelch: self.squelch(),
            nav: nav.active,
            nav_standby: self.session.nav_monitoring.then_some(nav.standby),
            distance: self.setup.tunes_distance.then_some(nav.active),
        })
    }
}
