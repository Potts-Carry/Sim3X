//! A simulator, joined over the panel's link as one more display.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use sim_glass_link::DEFAULT_PORT;
use sim3x_avionics::command::{Command, Setting};
use sim3x_panel::{CrewAction, Shown};
use tracing::info;

use super::aboard::{Aboard, Answer};
use super::error::WalkError;
use super::gate::{Passage, changeable, is_done, passage};
use crate::arguments::Arguments;
use crate::session::{Session, Status};

/// How long the simulator has to answer the first call.
const JOINS: Duration = Duration::from_secs(20);
/// How long its navigation data may take to come.
const FETCHES: Duration = Duration::from_secs(180);
/// How long the display reads that data once it is there.
const READS: Duration = Duration::from_secs(8);
/// How long the avionics have to do what was asked.
const ANSWERS: Duration = Duration::from_secs(2);
/// How long a link that broke has to come back.
const RETURNS: Duration = Duration::from_secs(30);
/// The time between two looks at the link.
const LOOK: Duration = Duration::from_millis(10);
/// The file with the settings as they were before the walk.
const BEFORE: &str = "settings.before";
/// What the session says it is fetching while the display knows no airports yet.
const NAVIGATION_DATA: &str = "Navigation data";

/// A simulator, and what is to be put back in it.
pub(super) struct Host {
    session: Session,
    undo: Vec<Command>,
}

impl Host {
    /// Joins the simulator at `address`, whose aircraft must be parked, and keeps its settings
    /// in the folder `out`.
    pub(super) fn join_blocking(address: &str, out: &Path) -> Result<Self, WalkError> {
        // The display's own folder, so that nothing of the crew's display is touched.
        let folder = out.join("unit");
        std::fs::create_dir_all(&folder).map_err(WalkError::file(&folder))?;
        let mut host = Self::call_blocking(address, folder)?;
        host.fetch_blocking();
        host.stand()?;
        let (suite, _) = host.shown().ok_or(WalkError::Lost)?;
        let path = out.join(BEFORE);
        let before = postcard::to_stdvec(&changeable(&suite.settings))?;
        std::fs::write(&path, before).map_err(WalkError::file(&path))?;
        info!(path = %path.display(), "the settings of the simulator are kept");
        Ok(host)
    }

    fn call_blocking(address: &str, folder: PathBuf) -> Result<Self, WalkError> {
        let mut session = Session::begin(folder, DEFAULT_PORT, Arguments::default());
        session.call(address);
        let mut host = Self {
            session,
            undo: Vec::new(),
        };
        let joined = host.wait_blocking(JOINS, |session| {
            session.shown().is_some() || matches!(session.status(), Status::Idle(_))
        });
        match host.session.status() {
            Status::Idle(why) => Err(WalkError::NoAnswer(why)),
            _ if !joined => Err(WalkError::NoAnswer("it sends nothing".to_owned())),
            _ => Ok(host),
        }
    }

    /// Waits for the navigation data; what comes too late is only not found on the pages.
    fn fetch_blocking(&mut self) {
        self.wait_blocking(FETCHES, |session| {
            !matches!(
                session.status(),
                Status::Linked { fetching: Some((what, _)), .. } if what == NAVIGATION_DATA
            )
        });
        self.wait_blocking(READS, |_| false);
    }

    /// Follows the simulator until `done`, for at most `patience`. True when it was done.
    fn wait_blocking(&mut self, patience: Duration, done: impl Fn(&Session) -> bool) -> bool {
        let began = Instant::now();
        loop {
            self.session.step();
            if done(&self.session) {
                return true;
            }
            if began.elapsed() > patience {
                return false;
            }
            std::thread::sleep(LOOK);
        }
    }

    /// Looks whether the aircraft is parked.
    fn stand(&self) -> Result<(), WalkError> {
        let (suite, _) = self.shown().ok_or(WalkError::Lost)?;
        if suite.sensed.stands() {
            Ok(())
        } else {
            Err(WalkError::Moving)
        }
    }

    /// Sends `command` and waits until the avionics have done it.
    fn send_blocking(&mut self, command: Command) -> bool {
        let Some((suite, _)) = self.session.shown() else {
            return false;
        };
        let before = suite.selections;
        self.session.work(CrewAction::Command(command.clone()));
        self.wait_blocking(ANSWERS, |session| {
            let shown = session.shown();
            shown.is_some_and(|(suite, _)| is_done(&command, before, suite))
        })
    }
}

impl Aboard for Host {
    fn shown(&self) -> Option<Shown<'_>> {
        self.session.shown()
    }

    fn ask_blocking(&mut self, command: Command) -> Answer {
        let Some((suite, _)) = self.session.shown() else {
            return Answer::Unanswered;
        };
        let undo = match passage(&command, suite) {
            Passage::Held(part) => return Answer::Held(part),
            Passage::Undone(undo) => *undo,
        };
        if undo == command {
            return Answer::AlreadySo;
        }
        // It may be done later than anybody waits for it, so it is undone in any case.
        self.undo.push(undo);
        if self.send_blocking(command) {
            Answer::Done
        } else {
            Answer::Unanswered
        }
    }

    fn put_back_blocking(&mut self) -> Result<(), WalkError> {
        let mut left = Vec::new();
        while let Some(command) = self.undo.pop() {
            let name = sim3x::unit::command_name(&command);
            if !self.send_blocking(command.clone()) && !self.send_blocking(command) {
                left.push(name);
            }
        }
        if left.is_empty() {
            Ok(())
        } else {
            Err(WalkError::NotPutBack(left.join(", ")))
        }
    }

    fn go_on_blocking(&mut self) -> Result<(), WalkError> {
        if !self.wait_blocking(RETURNS, |session| session.shown().is_some()) {
            return Err(WalkError::Lost);
        }
        self.stand()
    }
}

/// Gives the simulator at `address` the settings in the file at `path`.
pub(super) fn put_back_blocking(address: &str, path: &Path) -> Result<(), WalkError> {
    let bytes = std::fs::read(path).map_err(WalkError::file(path))?;
    let settings: Vec<Setting> = postcard::from_bytes(&bytes)?;
    let folder = path.with_extension("unit");
    std::fs::create_dir_all(&folder).map_err(WalkError::file(&folder))?;
    let mut host = Host::call_blocking(address, folder)?;
    host.stand()?;
    host.undo = settings.into_iter().map(Command::Set).collect();
    host.put_back_blocking()
}
