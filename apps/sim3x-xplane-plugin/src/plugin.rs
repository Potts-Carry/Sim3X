//! What the plugin does, without anything unsafe.

use std::ffi::c_int;
use std::net::{Ipv4Addr, SocketAddr};
use std::time::{Duration, Instant};

use sim3x_cockpit::xplane::servos::{DEFLECTIONS, OVERRIDE, Watch};
use sim3x_cockpit::xplane::{COMMANDS, Keys};
use sim3x_cockpit::{DEFAULT_PORT, Glass, Hand, Phase, Said, Screen, Tally};

use crate::aim::Aim;
use crate::entry;
use crate::gl::{self, Texture};
use crate::raw::{COMMAND_BEGIN, COMMAND_END, MOUSE_DOWN, MOUSE_DRAG, MOUSE_UP};
use crate::shared::Shared;
use crate::sim::{DataRef, Device, EveryFrame, Sim, TakenCommands, Window};
use crate::weather::Weather;
use crate::yoke;

/// The size of the pilot's screen, texels.
const SIZE: [u32; 2] = [1_024, 768];
/// Environment variable with another port for the panel's program.
const PORT_ENV: &str = "SIM3X_COCKPIT_PORT";

/// X-Plane asks for the screen in every frame that needs it. After this long it does not.
const ASKED: Duration = Duration::from_secs(1);

/// What the screen showed when X-Plane asked for it last.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Shows {
    Panel,
    /// X-Plane's own instrument: there is no present picture of the panel.
    NoPicture,
    /// X-Plane's own instrument, which is dark: there is a picture, but no power.
    NoPower,
}

/// All that decides what is on the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct State {
    shows: Shows,
    asked: bool,
    powered: bool,
    fitted: bool,
}

/// The plugin while it is enabled. Its fields are dropped in this order: what X-Plane calls
/// goes first.
#[derive(Debug)]
pub(crate) struct Plugin {
    _loop: EveryFrame,
    _commands: TakenCommands,
    window: Window,
    device: Device,
    screen: Screen,
    texture: Option<Texture>,
    /// The textures of the panel's program, and whether the newest picture is in them.
    shared: Option<Shared>,
    is_shared: bool,
    /// Whether the panel has been told what OpenGL can do here.
    offered: bool,
    sim: Sim,
    hand: Hand,
    keys: Keys,
    servos: Option<Servos>,
    weather: Option<Weather>,
    window_shown: bool,
    linked: bool,
    aim: Option<Aim>,
    mouse_found: bool,
    mouse_aimed: bool,
    /// Where the mouse wheel was turned already.
    wheel_found: Vec<&'static str>,
    drawn: Tally,
    filled: Tally,
    taken: Tally,
    asked: Option<Instant>,
    shows: Shows,
    seen: Option<State>,
    told: Option<State>,
}

impl Plugin {
    /// Takes the pilot's screen, its knobs and its keys, and looks for the panel's program.
    pub(crate) fn enable(sim: Sim) -> Option<Self> {
        let port = std::env::var(PORT_ENV).ok();
        let port = port.and_then(|port| port.trim().parse().ok());
        let address = SocketAddr::from((Ipv4Addr::LOCALHOST, port.unwrap_or(DEFAULT_PORT)));
        let screen = Screen::open(address, SIZE)
            .inspect_err(|error| sim.log(&format!("no screen: {error}")))
            .ok()?;
        let Some(device) = sim.customize(entry::device()) else {
            sim.log("X-Plane does not let the pilot's screen be drawn");
            return None;
        };
        let window = sim.open_window(entry::window())?;
        let commands = sim.take_commands(COMMANDS.map(|command| command.name), entry::command);
        let known = commands.count();
        sim.log(&format!(
            "waits for sim3x-display --cockpit at {address}, with {known} knobs and keys"
        ));
        Some(Self {
            _loop: sim.every_frame(entry::frame),
            _commands: commands,
            window,
            device,
            screen,
            texture: None,
            shared: None,
            is_shared: false,
            offered: false,
            sim,
            hand: Hand::over(SIZE),
            keys: Keys::default(),
            servos: Servos::of(sim),
            weather: Weather::open(sim),
            window_shown: false,
            linked: false,
            aim: Aim::at(sim, SIZE),
            mouse_found: false,
            mouse_aimed: false,
            wheel_found: Vec::new(),
            drawn: Tally::default(),
            filled: Tally::default(),
            taken: Tally::default(),
            asked: None,
            shows: Shows::NoPicture,
            seen: None,
            told: None,
        })
    }

    /// Draws the pilot's screen, and says whether X-Plane is to draw its own instrument.
    pub(crate) fn draw(&mut self) -> bool {
        let began = Instant::now();
        self.asked = Some(began);
        self.share(began);
        let ours = match self.screen.look() {
            Glass::Dark => {
                if let Some(shared) = &mut self.shared {
                    shared.forget();
                }
                false
            }
            // Before the first picture is in the texture there is nothing to go on with.
            Glass::Same | Glass::Busy => self.is_filled(),
            Glass::New(picture) => {
                let sim = self.sim;
                let first = self.texture.is_none();
                let texture = self.texture.get_or_insert_with(|| Texture::new(sim));
                let filled = texture.fill(&picture);
                self.screen.give_back(picture);
                self.is_shared = false;
                self.filled.add(began.elapsed());
                if first {
                    let [_, _, width, height] = gl::viewport();
                    sim.log(&format!(
                        "the first picture is there: {filled}; X-Plane's screen is {width} x {height}"
                    ));
                }
                self.is_filled()
            }
        };
        // Without power X-Plane's own instrument is what is dark. Ours would be lit.
        self.shows = match ours {
            false => Shows::NoPicture,
            true if self.device.is_powered() => Shows::Panel,
            true => Shows::NoPower,
        };
        let ours = self.shows == Shows::Panel;
        if ours {
            match (&self.shared, &self.texture) {
                (Some(shared), _) if self.is_shared => shared.draw(),
                (_, Some(texture)) => texture.draw(),
                _ => {}
            }
            self.drawn.add(began.elapsed());
        }
        !ours
    }

    /// Does what the panel's program asks about textures it shares, in the draw call.
    fn share(&mut self, began: Instant) {
        if !self.offered {
            self.offered = true;
            self.sim.log(&gl::offer());
            if let Some(device) = gl::sharing() {
                self.screen.name_device(device);
            }
        }
        let came = self.screen.came();
        if came.ended {
            self.shared = None;
            self.is_shared = false;
        }
        if let Some(offer) = came.offer {
            let opened = Shared::open(self.sim, &offer, SIZE);
            let opened = opened.inspect_err(|why| {
                self.sim
                    .log(&format!("the picture goes through main memory: {why}"));
            });
            self.shared = opened.ok();
            self.screen.answer(self.shared.is_some());
        }
        let Some(shared) = &mut self.shared else {
            return;
        };
        if !came.ready.is_empty() {
            if shared.is_empty() {
                self.sim
                    .log("the picture stays in the graphics processor's memory");
            }
            shared.take(&came.ready);
            self.is_shared = true;
            self.taken.add(began.elapsed());
        }
        for texture in shared.freed() {
            self.screen.free(texture);
        }
    }

    fn is_filled(&self) -> bool {
        match &self.shared {
            Some(shared) if self.is_shared => shared.is_filled(),
            _ => self.texture.as_ref().is_some_and(Texture::is_filled),
        }
    }

    /// Whether the panel is on the screen of this aircraft, so that hands on it are ours.
    fn is_shown(&self) -> bool {
        self.is_filled() && self.screen.is_live() && self.device.is_fitted()
    }

    /// Goes on, once for every frame.
    ///
    /// X-Plane tells a plugin of the mouse on a screen in the 3D cockpit only where the aircraft
    /// was made for it. In others a click there opens an enlarged view. So as long as the mouse
    /// is over the screen, a window nobody sees takes the clicks, below every other window.
    pub(crate) fn step(&mut self) {
        let shown = self.is_shown();
        self.point(shown);
        if !shown {
            self.lift(Phase::Cancel);
        }
        let wanted = self.hand.takes_clicks();
        if wanted != self.window_shown {
            self.window_shown = wanted;
            if wanted {
                self.window.show();
            } else {
                self.window.hide();
            }
        }
        self.watch_servos();
        self.tell_news();
        self.tell_state();
        if let Some(weather) = &mut self.weather {
            weather.step();
        }
    }

    /// Gives the pilot the controls back when the avionics were killed with the servos engaged.
    fn watch_servos(&mut self) {
        let live = self.screen.is_live();
        if let Some(servos) = &mut self.servos
            && servos.let_go(live)
        {
            self.sim
                .log("the avionics are gone: their servos are taken off the controls");
        }
    }

    fn tell_news(&mut self) {
        let linked = self.screen.is_linked();
        if linked == self.linked {
            return;
        }
        self.linked = linked;
        let why = self.screen.take_news();
        let why = why.map_or_else(String::new, |error| format!(": {error}"));
        let line = if linked {
            "the panel's program is there".to_owned()
        } else {
            format!("the panel's program is gone{why}")
        };
        self.sim.log(&line);
    }

    /// Tells the log what the screen shows and why, whenever that changes and is the same in the
    /// next frame: the power may change between this and the drawing.
    fn tell_state(&mut self) {
        let state = State {
            shows: self.shows,
            asked: self.asked.is_some_and(|at| at.elapsed() < ASKED),
            powered: self.device.is_powered(),
            fitted: self.device.is_fitted(),
        };
        let settled = self.seen.replace(state) == Some(state);
        if !settled || self.told == Some(state) {
            return;
        }
        self.told = Some(state);
        let what = match state.shows {
            Shows::Panel => "the panel",
            Shows::NoPicture => "X-Plane's own, without a present picture of the panel",
            Shows::NoPower => "X-Plane's own, for the screen has no power",
        };
        let (asked, fitted) = (state.asked, state.fitted);
        let ratio = self.device.volts_ratio();
        self.sim.log(&format!(
            "the screen shows {what}; X-Plane asks for it: {asked}, has it: {fitted}, volts: {ratio:.3} of nominal"
        ));
    }

    /// Notes where the mouse is on the screen, if it is `shown` and has power.
    fn point(&mut self, shown: bool) {
        let lit = shown && self.device.is_powered();
        let told = lit.then(|| self.device.under_mouse()).flatten();
        if let (Some([x, y]), false) = (told, self.mouse_found) {
            self.mouse_found = true;
            self.sim.log(&format!(
                "X-Plane tells of the mouse on the screen: {x}, {y}"
            ));
        }
        let aim = self.aim.as_mut().filter(|_| lit && told.is_none());
        let aimed = aim.and_then(Aim::texel);
        if let (Some([x, y]), false) = (aimed, self.mouse_aimed) {
            self.mouse_aimed = true;
            self.sim.log(&format!(
                "the mouse is on the screen in the 3D cockpit: {x}, {y}"
            ));
        }
        self.hand.point(told.or(aimed));
    }

    fn lift(&mut self, phase: Phase) {
        let said = self.hand.lift(phase);
        self.say(said);
    }

    fn say(&self, said: Option<Said>) {
        if let Some(said) = said {
            self.screen.say(said);
        }
    }

    /// Takes the mouse button over the invisible window.
    pub(crate) fn click(&mut self, status: c_int) {
        let shown = self.is_shown();
        self.point(shown);
        self.button(status);
    }

    /// Takes the mouse button at a texel of the screen, where X-Plane tells of it, and says
    /// whether it was for the panel.
    pub(crate) fn touch(&mut self, texel: [c_int; 2], status: c_int) -> bool {
        if !self.takes_touches() {
            return false;
        }
        self.hand.point(Some(texel));
        self.button(status);
        true
    }

    /// In a window of its own the screen shows the panel without an aircraft that has it.
    fn takes_touches(&self) -> bool {
        self.is_filled() && self.screen.is_live()
    }

    fn button(&mut self, status: c_int) {
        match status {
            MOUSE_DOWN => {
                let said = self.hand.press();
                self.say(said);
            }
            MOUSE_DRAG => self.say(self.hand.drag()),
            MOUSE_UP => self.lift(Phase::Up),
            _ => {}
        }
    }

    /// Takes the mouse wheel over the invisible window.
    pub(crate) fn wheel(&mut self, rows: c_int) {
        let shown = self.is_shown();
        self.point(shown);
        self.tell_wheel("in the 3D cockpit", rows);
        self.say(self.hand.turn_wheel(rows));
    }

    /// Tells the log of the first turn of the mouse wheel in each place.
    pub(crate) fn tell_wheel(&mut self, place: &'static str, rows: c_int) {
        if !self.wheel_found.contains(&place) {
            self.wheel_found.push(place);
            self.sim
                .log(&format!("the mouse wheel is turned {place}, by {rows}"));
        }
    }

    /// Takes the mouse wheel at a texel of the screen, where X-Plane tells of it, and says
    /// whether it was for the panel.
    pub(crate) fn wheel_at(&mut self, texel: [c_int; 2], rows: c_int) -> bool {
        if !self.takes_touches() {
            return false;
        }
        self.hand.point(Some(texel));
        self.tell_wheel("on X-Plane's enlarged screen", rows);
        self.say(self.hand.turn_wheel(rows));
        true
    }

    /// Takes a phase of the command at `index`, and says whether X-Plane is to have it.
    pub(crate) fn command(&mut self, index: usize, phase: c_int) -> bool {
        match phase {
            COMMAND_BEGIN => {
                let shown = self.is_shown();
                let said = self.keys.begin(index, shown);
                self.say(said);
                let flies = self.servos.as_ref().is_some_and(Servos::are_engaged);
                if !shown && self.keys.disconnects(index, flies) {
                    yoke::disconnect();
                }
                !self.keys.holds(index)
            }
            COMMAND_END => {
                let held = self.keys.holds(index);
                let said = self.keys.end(index);
                self.say(said);
                !held
            }
            _ => !self.keys.holds(index),
        }
    }

    /// Lets go of the screen when another aircraft comes.
    pub(crate) fn change_aircraft(&mut self) {
        self.lift(Phase::Cancel);
        if let Some(aim) = &mut self.aim {
            aim.forget();
        }
    }
}

/// The servos of the autopilot in X-Plane.
#[derive(Debug)]
struct Servos {
    engaged: DataRef,
    deflections: [DataRef; 2],
    watch: Watch,
}

impl Servos {
    fn of(sim: Sim) -> Option<Self> {
        let [roll, pitch] = DEFLECTIONS.map(|name| sim.dataref(name));
        Some(Self {
            engaged: sim.dataref(OVERRIDE)?,
            deflections: [roll?, pitch?],
            watch: Watch::default(),
        })
    }

    /// Whether they have the controls.
    fn are_engaged(&self) -> bool {
        self.engaged.is_on()
    }

    /// Lets go of servos that were left behind, and says whether it did.
    fn let_go(&mut self, live: bool) -> bool {
        let engaged = self.engaged.is_on();
        let deflections = engaged.then(|| self.deflections.map(DataRef::number));
        let left = self.watch.look(Instant::now(), live, deflections);
        if left {
            self.engaged.turn_off();
        }
        left
    }
}

impl Drop for Plugin {
    fn drop(&mut self) {
        let (drawn, filled, taken) = (self.drawn, self.filled, self.taken);
        self.sim.log(&format!("drew the screen {drawn}"));
        self.sim
            .log(&format!("of these with a new picture {filled}"));
        self.sim
            .log(&format!("and with one in shared memory {taken}"));
    }
}
