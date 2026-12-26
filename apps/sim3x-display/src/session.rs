//! Whose avionics are shown: a simulator's, found on the network, or a demonstration's.

mod library;
mod picture;
#[cfg(test)]
mod tests;

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::{Duration, Instant};

use sim_glass_link::{Fetched, Found, LinkError, Station, search};
use sim_glass_maps::Charts;
use sim3x_avionics::Suite;
use sim3x_avionics::aircraft::{c172s, c172s_with_glide};
use sim3x_avionics::demo::Flier;
use sim3x_panel::{CrewAction, PROTOCOL, Panel, Received, Shown, Storage};
use tracing::{info, warn};

use crate::arguments::Arguments;
use crate::bell::Bell;
use library::Library;
use picture::Sent;

/// How long a simulator has to answer a call; one on a busy computer may need a while.
const PATIENCE: Duration = Duration::from_secs(6);
/// The time between two calls to a simulator that has gone.
const CALL_AGAIN: Duration = Duration::from_secs(2);
/// A simulator that sends nothing for this long is no longer shown as if it flew.
const SILENCE: Duration = Duration::from_millis(1_500);
/// The most the demonstration makes up for at once, after the display was put away.
const CATCH_UP: Duration = Duration::from_millis(250);
/// The file with the address of the last simulator.
const ADDRESS: &str = "simulator.txt";

type Link = Station<Received, CrewAction>;

/// What the session is doing.
enum Doing {
    /// It asks everyone on the network. One may have answered whose panel it cannot show.
    Looking {
        found: Receiver<Found>,
        other: Option<Found>,
    },
    /// It calls the simulator at an address it was given, or knew.
    Calling {
        address: SocketAddr,
        answer: Receiver<Result<Link, LinkError>>,
        /// What it does if nobody answers.
        otherwise: Otherwise,
    },
    /// It will call again.
    Waiting { address: SocketAddr, since: Instant },
    /// It shows a simulator's avionics.
    Linked(Box<Linked>),
    /// It flies by itself.
    Demonstration(Box<Flier>, Instant),
    /// It has given up, for this reason.
    Idle(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Otherwise {
    Look,
    CallAgain,
    GiveUp,
}

struct Linked {
    station: Link,
    shown: Option<Box<Suite>>,
    heard: Instant,
    /// The link was lost before this one, and nothing has come since.
    lost: bool,
    /// How many pictures from the devices are on the card there.
    pictures: u32,
    /// The picture that is on its way.
    sent: Sent,
}

/// What to tell the crew.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Status {
    Looking,
    Calling(SocketAddr),
    /// The link broke, and it is trying to restore it.
    Lost(SocketAddr),
    Linked {
        host: String,
        /// What is being fetched from it, and how far that is.
        fetching: Option<(&'static str, Fetched)>,
    },
    Demonstration,
    Idle(String),
}

/// Whose avionics are shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Whose {
    Simulator,
    Demonstration,
}

/// Avionics that can be heard.
pub(crate) struct Heard<'a> {
    pub(crate) whose: Whose,
    /// The number of the link or the demonstration, another for each.
    pub(crate) number: u32,
    pub(crate) suite: &'a Suite,
}

/// What shows the avionics and finds them.
pub(crate) struct Session {
    folder: PathBuf,
    port: u16,
    doing: Doing,
    /// How many simulators and demonstrations it has shown.
    number: u32,
    library: Library,
    /// The card of the demonstration; a simulator has its own.
    storage: Option<Storage>,
    /// What the demonstration is to show.
    arguments: Arguments,
    /// Rung when avionics have come from the simulator.
    news: Bell,
}

impl Session {
    /// Calls the simulator the `arguments` name, else the one used last, or looks for one that
    /// listens on `port`, unless they ask for the demonstration: in it alone it can fail
    /// anything and choose the aircraft. What is to be kept is kept in `folder`.
    pub(crate) fn begin(folder: PathBuf, port: u16, arguments: Arguments) -> Self {
        let known = std::fs::read_to_string(folder.join(ADDRESS)).ok();
        let known = known.and_then(|text| text.trim().parse().ok());
        let doing = match (arguments.simulator, known) {
            // It may be started after the display.
            (Some(named), _) => call(named, Otherwise::CallAgain),
            (None, Some(known)) => call(known, Otherwise::Look),
            (None, None) => look(port),
        };
        let demonstrates = arguments.demonstrate();
        let mut session = Self {
            library: Library::new(folder.join("data")),
            storage: Storage::open_blocking(&folder)
                .inspect_err(|error| warn!(%error, "there is no memory card"))
                .ok(),
            folder,
            port,
            number: 0,
            doing,
            arguments,
            news: Bell::default(),
        };
        if demonstrates {
            session.demonstrate();
        }
        session
    }

    /// Saves a picture of `panel` if the crew asked for one, on the card of the avionics that
    /// it shows.
    pub(crate) fn picture_blocking(&self, panel: &mut Panel, gpu: (&wgpu::Device, &wgpu::Queue)) {
        match (&self.doing, &self.storage) {
            (Doing::Linked(linked), _) => {
                let (kept, link) = (linked.pictures, &linked.station);
                linked.sent.go_on_blocking(kept, link, panel, gpu);
            }
            (_, Some(storage)) => storage.picture_blocking(panel, gpu),
            _ => {}
        }
    }

    /// Rings when avionics have come from the simulator, so that nobody has to look for them.
    pub(crate) fn news(&self) -> Bell {
        self.news.clone()
    }

    /// Looks for simulators on the network.
    pub(crate) fn look(&mut self) {
        self.doing = look(self.port);
    }

    /// Calls the simulator at what a person wrote for its address.
    pub(crate) fn call(&mut self, written: &str) {
        let port = self.port;
        let address = written
            .parse()
            .or_else(|_| written.parse().map(|ip| SocketAddr::new(ip, port)));
        self.doing = match address {
            Ok(address) => call(address, Otherwise::GiveUp),
            Err(_) => Doing::Idle(format!("\"{written}\" is no address")),
        };
    }

    /// Flies the demonstration.
    pub(crate) fn demonstrate(&mut self) {
        let fitted = if self.arguments.emergency_glide {
            c172s_with_glide
        } else {
            c172s
        };
        let mut flier = Box::new(Flier::touring_in(fitted("N12345")));
        flier.standby = true;
        if self.storage.is_none() {
            flier.suite.insert_new_card();
        }
        flier.fault = |sensed| sensed.demonstration = true;
        for planned in &self.arguments.failures {
            let from_s = flier.uptime_s + planned.after_s;
            flier.failures.fail_at(planned.failure, from_s);
        }
        self.number = self.number.wrapping_add(1);
        self.doing = Doing::Demonstration(flier, Instant::now());
    }

    pub(crate) fn status(&self) -> Status {
        match &self.doing {
            Doing::Looking { .. } => Status::Looking,
            Doing::Calling {
                address,
                otherwise: Otherwise::CallAgain,
                ..
            }
            | Doing::Waiting { address, .. } => Status::Lost(*address),
            Doing::Calling { address, .. } => Status::Calling(*address),
            Doing::Linked(linked) if linked.is_silent() => Status::Lost(linked.station.address()),
            Doing::Linked(linked) => Status::Linked {
                host: linked.station.host().to_owned(),
                fetching: self.library.fetching(&linked.station),
            },
            Doing::Demonstration(..) => Status::Demonstration,
            Doing::Idle(why) => Status::Idle(why.clone()),
        }
    }

    /// The avionics as they are now, if anyone's are known.
    pub(crate) fn shown(&self) -> Option<Shown<'_>> {
        match &self.doing {
            Doing::Linked(linked) if !linked.is_silent() => {
                Some((linked.shown.as_deref()?, self.library.database()))
            }
            Doing::Demonstration(flier, _) => Some((&flier.suite, &flier.world)),
            _ => None,
        }
    }

    /// The avionics as they are now, for whoever makes them heard.
    pub(crate) fn heard(&self) -> Option<Heard<'_>> {
        let (suite, _) = self.shown()?;
        let whose = match self.doing {
            Doing::Demonstration(..) => Whose::Demonstration,
            _ => Whose::Simulator,
        };
        Some(Heard {
            whose,
            number: self.number,
            suite,
        })
    }

    /// The charts at hand, once whenever they have changed.
    pub(crate) fn new_charts(&mut self) -> Option<Charts> {
        self.library.new_charts()
    }

    /// Has the avionics do what the crew did.
    pub(crate) fn work(&mut self, action: CrewAction) {
        match (&mut self.doing, action) {
            (Doing::Linked(linked), action) => {
                if let Err(error) = linked.station.send(&action) {
                    warn!(%error, "an action is lost");
                }
            }
            (Doing::Demonstration(flier, _), CrewAction::Command(command)) => flier.send(command),
            _ => {}
        }
    }

    /// Goes on with what it is doing, once for every frame.
    pub(crate) fn step(&mut self) {
        self.library.step();
        let next = match &mut self.doing {
            Doing::Looking { found, other } => looked(found, other),
            Doing::Calling {
                address,
                answer,
                otherwise,
            } => {
                let (address, otherwise) = (*address, *otherwise);
                match answer.try_recv() {
                    Ok(Ok(station)) => Some(self.join(station, otherwise == Otherwise::CallAgain)),
                    Ok(Err(error)) => {
                        info!(%address, %error, "no link to a simulator");
                        Some(self.unanswered(address, otherwise, &error))
                    }
                    Err(TryRecvError::Empty) => None,
                    Err(TryRecvError::Disconnected) => {
                        Some(Doing::Idle("The call could not be made".to_owned()))
                    }
                }
            }
            Doing::Waiting { address, since } => {
                (since.elapsed() >= CALL_AGAIN).then(|| call(*address, Otherwise::CallAgain))
            }
            Doing::Linked(linked) => linked.step(&mut self.library),
            Doing::Demonstration(flier, flown) => {
                demonstrate(flier, flown);
                None
            }
            Doing::Idle(_) => None,
        };
        if let Some(next) = next {
            self.doing = next;
        }
        if let (Doing::Demonstration(flier, _), Some(storage)) =
            (&mut self.doing, &mut self.storage)
            && let Some(command) = storage.card_blocking(&flier.suite)
        {
            flier.send(command);
        }
    }

    /// Keeps the `address` for the next start, unless it was named for this one alone.
    fn keep_blocking(&self, address: SocketAddr) {
        if self.arguments.simulator == Some(address) {
            return;
        }
        if let Err(error) = std::fs::write(self.folder.join(ADDRESS), address.to_string()) {
            warn!(%error, "the simulator's address is not kept");
        }
    }

    /// Shows what comes from `station`, whose link was `lost` before or is the first.
    fn join(&mut self, station: Link, lost: bool) -> Doing {
        self.keep_blocking(station.address());
        let news = self.news();
        station.ring_with(move || news.ring());
        self.library.fetch_from(&station);
        self.number = self.number.wrapping_add(1);
        Doing::Linked(Box::new(Linked {
            station,
            shown: None,
            heard: Instant::now(),
            lost,
            pictures: 0,
            sent: Sent::default(),
        }))
    }

    fn unanswered(&self, address: SocketAddr, otherwise: Otherwise, error: &LinkError) -> Doing {
        match (otherwise, error) {
            // To call or look again would not make the other end another one.
            (
                _,
                LinkError::OtherVersion { .. } | LinkError::OtherPanel { .. } | LinkError::Older,
            )
            | (Otherwise::GiveUp, _) => Doing::Idle(reason(error)),
            (Otherwise::Look, _) => look(self.port),
            (Otherwise::CallAgain, _) => Doing::Waiting {
                address,
                since: Instant::now(),
            },
        }
    }
}

impl Linked {
    /// Takes the newest avionics, and says what to do once there will be no more.
    fn step(&mut self, library: &mut Library) -> Option<Doing> {
        if let Some(received) = self.station.latest() {
            library.go_by(received.suite.sensed.utc_s);
            self.shown = Some(received.suite);
            self.pictures = received.pictures;
            self.heard = Instant::now();
            self.lost = false;
            library.stand_on(received.ground);
        }
        library.go_on(&self.station);
        self.station.ended().map(|error| {
            info!(%error, "the link to the simulator ended");
            Doing::Waiting {
                address: self.station.address(),
                since: Instant::now(),
            }
        })
    }

    fn is_silent(&self) -> bool {
        self.lost || self.heard.elapsed() > SILENCE
    }
}

/// What to do about those who have answered.
fn looked(found: &Receiver<Found>, other: &mut Option<Found>) -> Option<Doing> {
    match found.try_recv() {
        Ok(host) if host.speaks(PROTOCOL) => {
            info!(address = %host.address, name = host.name, "found a simulator");
            Some(call(host.address, Otherwise::GiveUp))
        }
        Ok(host) => {
            *other = Some(host);
            None
        }
        Err(TryRecvError::Empty) => None,
        Err(TryRecvError::Disconnected) => Some(Doing::Idle(match other {
            Some(host) if host.panel == PROTOCOL.panel() => reason(&LinkError::OtherVersion {
                own: PROTOCOL.version(),
                other: host.version,
            }),
            Some(host) => reason(&LinkError::OtherPanel {
                panel: host.panel.clone(),
            }),
            None => "No simulator answers on this network".to_owned(),
        })),
    }
}

/// Flies `flier` as far as the clock has gone since it was `flown`.
fn demonstrate(flier: &mut Flier, flown: &mut Instant) {
    let step = Duration::from_secs_f64(sim3x_avionics::demo::STEP_S);
    let owed = flown.elapsed();
    if owed > CATCH_UP {
        *flown = Instant::now();
    } else if owed >= step {
        flier.fly(step.as_secs_f64());
        *flown += step;
    }
}

fn look(port: u16) -> Doing {
    Doing::Looking {
        found: search(port),
        other: None,
    }
}

fn call(address: SocketAddr, otherwise: Otherwise) -> Doing {
    let (tell, answer) = channel();
    let calling = std::thread::Builder::new()
        .name("call to a simulator".to_owned())
        .spawn(move || {
            // Someone who has since called another simulator does not wait for this one.
            tell.send(Link::connect_blocking(address, PROTOCOL, PATIENCE))
                .ok();
        });
    if let Err(error) = calling {
        warn!(%error, "no thread to call a simulator with");
    }
    Doing::Calling {
        address,
        answer,
        otherwise,
    }
}

/// What to tell a person about it.
fn reason(error: &LinkError) -> String {
    let said = error.to_string();
    let mut letters = said.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(letters).collect()
    })
}
