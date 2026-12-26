//! Another device of the network that shows the panel, such as a tablet beside the
//! simulator, and whose crew works it.

mod frames;
mod near;
mod pictures;
#[cfg(test)]
mod tests;

use std::net::SocketAddr;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use frames::Frames;
use near::Near;
use pictures::Pictures;
pub use pictures::parts;
use sim_glass_link::{Heard, Host, LinkError, Reach};
use sim3x_avionics::Suite;
use sim3x_avionics::navdata::NavDb;
use sim3x_avionics::sensed::Yoke;
use tracing::warn;

use crate::{CrewAction, PROTOCOL, Published, Survey};

/// The least time between two states of the avionics for another device while nobody does
/// anything. Of 60 frames a second it lets every second one through, also one that comes a
/// little early: the pictures would not follow each other evenly if that one waited for the
/// third. Of slower frames it is the mean time.
const PERIOD: Duration = Duration::from_millis(25);

/// Shows the avionics of whoever hosts them to every device that asks.
#[derive(Debug)]
pub struct PanelLink {
    host: Host<CrewAction>,
    survey: Survey,
    /// The time that the next state for other devices counts its own from: when the last one
    /// was shown, or was due.
    shown: Option<Instant>,
    /// When those on this computer are shown one.
    near: Near,
    frames: Frames,
    /// Devices whose crew holds a button on the yoke.
    holding: Vec<u32>,
    pictures: Pictures,
}

impl PanelLink {
    /// Listens on `address`, as `name`, and offers the devices the `files` they draw the
    /// panel's maps, charts and pages from.
    /// An address that others than this computer can reach is warned of in the log.
    ///
    /// # Errors
    ///
    /// When the address cannot be listened on.
    pub fn listen(address: SocketAddr, name: &str, files: &[PathBuf]) -> Result<Self, LinkError> {
        // Said before the first of them can come.
        if !address.ip().to_canonical().is_loopback() {
            warn!(
                %address,
                "the panel is open to the network: nothing guards the link, and anyone on the \
                 network can work the autopilot"
            );
        }
        let host = Host::listen(address, name, PROTOCOL)?;
        host.offer(files);
        Ok(Self {
            host,
            survey: Survey::default(),
            shown: None,
            near: Near::default(),
            frames: Frames::default(),
            holding: Vec::new(),
            pictures: Pictures::default(),
        })
    }

    /// Lets the devices go as a unit does that starts again, and offers them `files` when they
    /// come back.
    pub fn restart(&mut self, files: &[PathBuf]) {
        self.host.offer(files);
        self.host.dismiss();
        self.survey = Survey::default();
        self.shown = None;
        self.near.show_at_once();
    }

    /// Where it listens.
    #[must_use]
    pub const fn address(&self) -> SocketAddr {
        self.host.address()
    }

    /// Whether a device shows the panel.
    #[must_use]
    pub fn has_stations(&self) -> bool {
        self.host.stations() > 0
    }

    /// Has `work` do what the crews at the devices asked since this was last called. The
    /// buttons a crew held on the yoke are let go of when its device leaves. The next
    /// [`show`](Self::show) is their answer, and does not wait for its time.
    pub fn hear(&mut self, mut work: impl FnMut(CrewAction)) {
        for heard in self.host.heard() {
            let heard = self.pictures.take(heard);
            if let Some(action) = heard.and_then(|heard| asked(&mut self.holding, heard)) {
                work(action);
                self.shown = None;
                self.near.show_at_once();
            }
        }
    }

    /// Has `keep` put each picture of the screen that has come from a device on the unit's card.
    /// It says whether it did, and the device tells its crew.
    pub fn keep_pictures(&mut self, keep: impl FnMut(&[u8]) -> bool) {
        if self.pictures.keep(keep) {
            self.shown = None;
            self.near.show_at_once();
        }
    }

    /// Another frame of the simulator came `at` this time. The host tells of every one, and of
    /// nothing else: how they follow each other says when they are shown.
    pub fn frame(&mut self, at: Instant) {
        self.frames.came(at);
        self.near.frame(&self.frames);
    }

    /// The simulator pauses, and no frame is missed until the next.
    pub const fn pause(&mut self) {
        self.frames.pause();
    }

    /// Whether the simulator has fewer than 60 frames a second. The states are then shown when
    /// they are due, 40 a second, and else with every second frame, evenly.
    #[must_use]
    pub const fn has_slow_frames(&self) -> bool {
        self.frames.are_slow()
    }

    /// Shows the devices the avionics as they are, and the ground around the aircraft as
    /// `database` knows it. This may be called as often as the host likes: while nobody does
    /// anything they are sent no more than a display can show. A display on this computer, such
    /// as that of a simulator's cockpit, is shown every frame of the simulator up to about 120
    /// a second, and one across the network, such as a tablet, 30 or 40 a second.
    pub fn show(&mut self, suite: &Suite, database: &dyn NavDb) {
        let now = Instant::now();
        let reach = match (self.near.is_due(now), is_due(self.shown, now)) {
            (true, true) => Reach::All,
            (true, false) => Reach::Near,
            (false, true) => Reach::Far,
            (false, false) => return,
        };
        if !self.has_stations() {
            return;
        }
        if reach != Reach::Far {
            self.near.shown(now);
        }
        if reach != Reach::Near {
            self.shown = Some(following(self.shown, now, self.frames.are_slow()));
        }
        if let Some(fix) = suite.sensed.gps {
            self.survey.go_on(fix.at, |at| database.terrain_ft(at));
        }
        let ground = self.survey.ground();
        let published = Published {
            suite,
            ground,
            pictures: self.pictures.kept(),
        };
        if let Err(error) = self.host.publish_to(reach, &published) {
            warn!(%error, "the panel is not shown to other devices");
        }
    }
}

/// Whether a state is to be shown `now`, where the last one `shown` counts from then.
fn is_due(shown: Option<Instant>, now: Instant) -> bool {
    shown.is_none_or(|at| now.saturating_duration_since(at) >= PERIOD)
}

/// What the state after the one that is shown `now` counts its time from. That is now, so that
/// of 60 frames a second every second one is shown. With `slow` frames it is when this one was
/// due: of frames 20 ms apart every second one would else be lost, and with it the rest of
/// each period. What was missed for a period or longer is not made up for.
fn following(shown: Option<Instant>, now: Instant, slow: bool) -> Instant {
    let due = shown.filter(|_| slow).map(|at| at + PERIOD);
    due.filter(|due| now.saturating_duration_since(*due) < PERIOD)
        .unwrap_or(now)
}

/// What the crew at a device asks with `heard`, where `holding` are the devices with a hand
/// on the yoke.
fn asked(holding: &mut Vec<u32>, heard: Heard<CrewAction>) -> Option<CrewAction> {
    match heard {
        Heard::Joined(_) => None,
        Heard::Action(station, action) => {
            if let CrewAction::Hold(yoke) = action {
                holding.retain(|other| *other != station);
                holding.extend((yoke != Yoke::default()).then_some(station));
            }
            Some(action)
        }
        Heard::Left(station) => {
            let held = holding.contains(&station);
            holding.retain(|other| *other != station);
            held.then(|| CrewAction::Hold(Yoke::default()))
        }
    }
}
