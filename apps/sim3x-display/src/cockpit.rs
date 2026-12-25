//! The panel on a screen inside a simulator's cockpit, whose plugin asks for the picture.
//!
//! The session and the panel are those of the window. Only the picture goes elsewhere, and the
//! hands come from there.

mod controls;
mod easel;
mod ground;
#[cfg(test)]
mod tests;

use std::net::SocketAddr;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use sim_glass::TouchPhase;
use sim_glass_link::DEFAULT_PORT;
use sim3x_cockpit::{Heard, Phase, Said, Server, Worked};
use tracing::{info, warn};

use crate::arguments::Arguments;
use crate::error::DisplayError;
use crate::places::Places;
use crate::session::{Session, Status};
use crate::sound::Sound;
use controls::place_of;
use easel::Easel;

/// The time between two pictures, that of a simulator's avionics.
const FRAME: Duration = Duration::from_millis(33);
/// The time between two searches for a simulator. Nobody is there to ask for one.
const LOOK_AGAIN: Duration = Duration::from_secs(3);
/// The finger on the picture.
const FINGER: u32 = 0;
/// The first of the fingers on the cockpit's own controls, one for each.
const CONTROLS: u32 = 1;

/// Shows the panel to the cockpit that asks for it at `address`, for as long as the program
/// runs.
///
/// # Errors
///
/// When the address cannot be listened on, or there is no graphics processor or no lettering to
/// draw the panel with.
pub(crate) fn run_blocking(arguments: &Arguments, address: SocketAddr) -> Result<(), DisplayError> {
    let places = Places::of_user();
    // It is another unit than the one in the window, and both may run.
    let memory = places.memory.join("cockpit");
    if let Err(error) = std::fs::create_dir_all(&memory) {
        warn!(%error, "nothing will be kept for the next time");
    }
    let server = Server::listen(address)?;
    info!(address = %server.address(), "the panel waits for a cockpit");
    let session = Session::begin(memory, DEFAULT_PORT, arguments.clone());
    let mut unit = Unit::new(server, session, places.tiles)?;
    loop {
        let began = Instant::now();
        unit.step_blocking()?;
        std::thread::sleep(FRAME.saturating_sub(began.elapsed()));
    }
}

/// The panel in the cockpit.
struct Unit {
    server: Server,
    session: Session,
    sound: Sound,
    easel: Easel,
    /// Fingers that are down, and where.
    down: Vec<(u32, [f64; 2])>,
    looked: Instant,
    /// The size of the picture that was asked for last.
    size: Option<[u32; 2]>,
}

impl Unit {
    fn new(server: Server, session: Session, tiles: PathBuf) -> Result<Self, DisplayError> {
        Ok(Self {
            server,
            session,
            sound: Sound::new(),
            easel: Easel::new(tiles)?,
            down: Vec::new(),
            looked: Instant::now(),
            size: None,
        })
    }

    fn step_blocking(&mut self) -> Result<(), DisplayError> {
        self.session.step();
        self.sound.follow(&self.session);
        if matches!(self.session.status(), Status::Idle(_)) && self.looked.elapsed() > LOOK_AGAIN {
            self.looked = Instant::now();
            self.session.look();
        }
        let size = self.server.wanted();
        if size != self.size {
            info!(?size, "the cockpit asks for the panel");
            self.size = size;
        }
        // Before the hands, which are at places of the picture.
        if let Some(size) = size {
            self.easel.stand_in(size);
        }
        for heard in self.server.heard() {
            self.hear(heard);
        }
        self.hold();
        if let Some(charts) = self.session.new_charts() {
            self.easel.use_charts(charts);
        }
        let shown = self.session.shown();
        let (Some(size), Some(shown)) = (size, shown) else {
            self.server.show(None);
            return Ok(());
        };
        let rgba = self.easel.draw_blocking(size, shown)?;
        self.server.show(Some(rgba));
        self.easel.save_picture_blocking(&self.session);
        Ok(())
    }

    fn hear(&mut self, heard: Heard) {
        match heard {
            Heard::Said(Said::Touch { phase, at }) => {
                let phase = match phase {
                    Phase::Down => TouchPhase::Down,
                    Phase::Move => TouchPhase::Move,
                    Phase::Up => TouchPhase::Up,
                    Phase::Cancel => TouchPhase::Cancel,
                };
                self.finger(FINGER, phase, at.map(f64::from));
            }
            Heard::Said(Said::Wheel { at, rows }) => {
                self.scroll(at.map(f64::from), f64::from(rows));
            }
            Heard::Said(Said::Control(control, worked)) => {
                let at = self.easel.pixel_of(place_of(control));
                let id = CONTROLS + control as u32;
                match worked {
                    Worked::Pressed => self.finger(id, TouchPhase::Down, at),
                    Worked::Released => self.finger(id, TouchPhase::Up, at),
                    Worked::Turned(by) => self.scroll(at, f64::from(by)),
                }
            }
            Heard::Left => {
                for (id, at) in std::mem::take(&mut self.down) {
                    self.finger(id, TouchPhase::Cancel, at);
                }
            }
        }
    }

    fn finger(&mut self, id: u32, phase: TouchPhase, at: [f64; 2]) {
        self.down.retain(|(down, _)| *down != id);
        if matches!(phase, TouchPhase::Down | TouchPhase::Move) {
            self.down.push((id, at));
        }
        let panel = self.easel.panel();
        let Some(shown) = self.session.shown() else {
            return;
        };
        if !panel.takes(id, phase, at) {
            return;
        }
        for action in panel.finger(id, phase, at, shown) {
            self.session.work(action);
        }
    }

    fn scroll(&mut self, at: [f64; 2], rows: f64) {
        let Some(shown) = self.session.shown() else {
            return;
        };
        for action in self.easel.panel().scroll(at, rows, shown) {
            self.session.work(action);
        }
    }

    /// Lets keys that are held count as held.
    fn hold(&mut self) {
        let Some(shown) = self.session.shown() else {
            return;
        };
        for action in self.easel.panel().held(shown) {
            self.session.work(action);
        }
    }
}
