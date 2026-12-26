//! The simulator, the avionics, the panels that show them, and the unit's disk, together.

#[cfg(test)]
mod tests;

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant, SystemTime};

use sim_glass_heights::Heights;
use sim3x_avionics::Suite;
use sim3x_avionics::navdata::NavDb;
use sim3x_navdata::{Parts, Sim3xNavDb};
use sim3x_panel::{PanelLink, Storage, navigation_data};
use tracing::{info, warn};

use crate::{Deck, Equipment, Heard, RecordOf, Setup, Simulator, terrain};

/// While the simulator does not answer for longer than this, the devices are shown nothing: an
/// attitude that stands still must not look alive. A display says so 1.5 seconds later, which is
/// before the sixth.
const UNANSWERED: Duration = Duration::from_secs(4);

/// What a step did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stepped {
    /// No record came that could be used, or the simulator said that it stands still.
    Alone,
    /// The avionics took a record, and the pilot has the controls.
    Heard,
    /// The avionics took a record, and moved the controls.
    Moved,
}

/// The flight deck beside the simulator `S`.
pub struct Host<S: Simulator> {
    simulator: S,
    deck: Deck<S::Equipment>,
    /// The controls were sent, and not given back since.
    moving: bool,
    link: PanelLink,
    storage: Storage,
    /// Where the navigation data of this computer is, besides what was installed from the
    /// unit's card.
    navdata: Vec<PathBuf>,
    /// Where the navigation data in use is, that installed from the card first.
    directories: Vec<PathBuf>,
    /// The heights of the ground, which outlive every start of the unit.
    heights: Option<Arc<Heights>>,
    /// The settings sent last, and when.
    set: Option<(S::Settings, Instant)>,
    /// When the simulator last sent a record or said that it stands still.
    answered: Option<Instant>,
    /// The devices are shown nothing now.
    hidden: bool,
}

impl<S: Simulator> std::fmt::Debug for Host<S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Host")
            .field("simulator", &S::NAME)
            .field("deck", &self.deck)
            .finish_non_exhaustive()
    }
}

impl<S: Simulator> Host<S> {
    /// Loads the navigation data and the unit's memory, and begins to listen for the
    /// devices that show the panel. The `simulator` is connected already. The heights of the
    /// ground are fetched around the aircraft once it has said where it is.
    ///
    /// # Errors
    ///
    /// When the address for the devices cannot be listened on, or the unit's folder cannot be used.
    pub fn open_blocking(simulator: S, setup: Setup) -> Result<Self, S::Error> {
        let heights = terrain::heights(&setup.folder, setup.terrain.clone());
        Self::with_heights_blocking(simulator, setup, heights)
    }

    fn with_heights_blocking(
        simulator: S,
        setup: Setup,
        heights: Option<Arc<Heights>>,
    ) -> Result<Self, S::Error> {
        let mut storage = Storage::open_blocking(&setup.folder)?;
        info!(folder = %setup.folder.display(), "the panel keeps its memory and its card");
        let navdata = if setup.navdata.is_empty() {
            navigation_data(SystemTime::now())
        } else {
            setup.navdata
        };
        let directories = storage.databases_blocking(navdata.clone());
        let database = terrain::database(&directories, None, heights.as_ref());
        let offered = files(&directories, &database);
        let link = PanelLink::listen(setup.panel, S::NAME, &offered)?;
        info!(address = %link.address(), "the panel can be shown with sim3x-display");
        let deck = Deck::new(
            S::NAME,
            storage.memory_blocking(),
            Box::new(database),
            &setup.failures,
            Instant::now(),
        );
        storage.powered_on(deck.suite());
        Ok(Self {
            simulator,
            deck,
            moving: false,
            link,
            storage,
            navdata,
            directories,
            heights,
            set: None,
            answered: None,
            hidden: false,
        })
    }

    /// The connection with the simulator.
    #[must_use]
    pub const fn simulator(&self) -> &S {
        &self.simulator
    }

    /// Where the devices that show the panel connect.
    #[must_use]
    pub const fn panel_address(&self) -> SocketAddr {
        self.link.address()
    }

    /// The navigation database the avionics use.
    #[must_use]
    pub fn database(&self) -> &dyn NavDb {
        self.deck.database()
    }

    /// The avionics.
    #[must_use]
    pub const fn suite(&self) -> &Suite {
        self.deck.suite()
    }

    /// Runs until `stop` is set, and then keeps the unit's memory.
    ///
    /// # Errors
    ///
    /// When the simulator's records can no longer be received.
    pub fn run_blocking(mut self, stop: &AtomicBool) -> Result<(), S::Error> {
        let mut ran = Ok(());
        while ran.is_ok() && !stop.load(Ordering::SeqCst) {
            ran = self.step_blocking(Instant::now()).map(|_| ());
        }
        if let Some(controls) = self.deck.let_go() {
            self.simulator.send_controls(&controls);
        }
        if self.moving {
            self.simulator.release_controls();
        }
        self.storage.keep_blocking(self.deck.suite().memory());
        info!("the panel's memory is kept");
        ran
    }

    /// Waits a little for the next record and has the avionics go on with it, or without it.
    /// Does what the crews at the panels ask, and shows them the outcome. It is `now` as this
    /// begins.
    ///
    /// # Errors
    ///
    /// When the simulator's records can no longer be received.
    pub fn step_blocking(&mut self, now: Instant) -> Result<Stepped, S::Error> {
        // The record comes some time after the turn has begun.
        let began = Instant::now();
        let heard = self.simulator.next_blocking(now, self.deck.is_deaf(now))?;
        match heard {
            Heard::Record(_) => self.link.frame(now + began.elapsed()),
            Heard::Paused | Heard::Silent => self.link.pause(),
            Heard::Nothing => {}
        }
        if matches!(heard, Heard::Record(_) | Heard::Paused) {
            self.answered = Some(now);
        }
        self.link.hear(|action| self.deck.work(action));
        self.link
            .keep_pictures(|png| self.storage.keep_picture_blocking(png));
        self.deck.attend(self.link.has_stations());
        while let Some(answer) = self.simulator.air() {
            self.deck.hear_air(answer);
        }
        let stepped = self.go_on(heard, now);
        if let Some(place) = self.deck.asks_air() {
            self.simulator.ask_air(place);
        }
        if !self.deck.is_deaf(now) && self.deck.has_power() {
            self.set(now);
        }
        if let Some(command) = self.storage.step_blocking(self.deck.suite()) {
            self.deck.command(command);
        }
        self.show(now);
        if self.deck.suite().updates.restart {
            info!("the panel starts again with the databases that were installed");
            self.restart_blocking();
        } else if let Some(utc_s) = self.deck.first_utc_s() {
            self.learn_time_blocking(utc_s);
        }
        if self.moving && !self.deck.has_controls() {
            self.simulator.release_controls();
            self.moving = false;
        }
        Ok(stepped)
    }

    /// Shows the devices the avionics, unless these wait at `now` for a simulator that has not
    /// answered for long. Avionics that wait no more flag their instruments themselves.
    fn show(&mut self, now: Instant) {
        let silence = self
            .answered
            .map(|answered| now.saturating_duration_since(answered));
        let hidden = silence.is_some_and(|silence| silence > UNANSWERED) && !self.deck.is_deaf(now);
        if hidden && !self.hidden {
            warn!(
                "{} does not answer: the panel shows nothing until it does",
                S::NAME
            );
        }
        self.hidden = hidden;
        if !hidden {
            self.link.show(self.deck.suite(), self.deck.database());
        }
    }

    /// Has the avionics go on with what was `heard` at `now`, and moves the controls.
    fn go_on(&mut self, heard: Heard<RecordOf<S>>, now: Instant) -> Stepped {
        let record = match heard {
            Heard::Record(record) => record,
            Heard::Paused => {
                self.deck.pause(now);
                return Stepped::Alone;
            }
            Heard::Silent => {
                self.deck.wait(now);
                return Stepped::Alone;
            }
            Heard::Nothing => {
                self.deck.go_on(now);
                return Stepped::Alone;
            }
        };
        // Before the avionics judge the ground there.
        if let Some((heights, at)) = self.heights.as_ref().zip(S::Equipment::at(&record)) {
            heights.look_around(at);
        }
        let controls = self.deck.hear(&record, now);
        if self.deck.has_answered() {
            self.simulator.turn_rival_off();
        }
        let Some(controls) = controls else {
            return Stepped::Heard;
        };
        self.simulator.send_controls(&controls);
        self.moving = true;
        Stepped::Moved
    }

    /// Goes by the time that the simulator tells first in a flight: only now is it known which
    /// airports are in force, and what the plans that were kept are to be looked up in. A cycle
    /// that begins in flight changes nothing: the avionics keep what they began with.
    fn learn_time_blocking(&mut self, utc_s: i64) {
        if Parts::has_other_airports(&self.directories, utc_s, self.deck.database()) {
            info!("the panel starts again with the airports that are in force on this day");
            self.restart_blocking();
        }
        self.deck.look_up_plans();
    }

    /// Starts the unit again with the databases that are on the disk now and in force.
    fn restart_blocking(&mut self) {
        self.directories = self.storage.databases_blocking(self.navdata.clone());
        let utc_s = self.deck.utc_s();
        let database = terrain::database(&self.directories, utc_s, self.heights.as_ref());
        let offered = files(&self.directories, &database);
        self.deck.restart_with(Box::new(database));
        self.link.restart(&offered);
    }

    /// Sends the simulator the settings that it wants.
    fn set(&mut self, now: Instant) {
        let settings = S::settings(self.deck.suite());
        let sent_ago = self
            .set
            .as_ref()
            .filter(|(sent, _)| *sent == settings)
            .map(|(_, at)| now.saturating_duration_since(*at));
        if self.simulator.wants(&settings, sent_ago) {
            self.simulator.send_settings(&settings);
            self.set = Some((settings, now));
        }
    }
}

/// The files the devices draw the panel's maps, charts and pages from.
fn files(directories: &[PathBuf], database: &Sim3xNavDb) -> Vec<PathBuf> {
    let mut files = Parts::files(directories);
    files.extend_from_slice(database.chart_files());
    files
}
