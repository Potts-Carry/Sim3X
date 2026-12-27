//! What is asked of the simulator, and what it says that belongs to a flight.
//!
//! The simulator goes on sending in its menus, in a pause and while the aircraft is moved
//! about by hand, and none of that is flown. The time of a flight is counted here, from the
//! frames that are: it begins at nothing with every flight.

use sim3x_avionics::earth::{LatLon, wrap_360};
use sim3x_avionics::sensed::Traffic;

use crate::servos::{self, Moved};
use crate::settings;
use crate::variables::{CLOCK, List, MASTER, Record, Values};
use crate::wire::{Data, Kind, Message, Order, Period};
use crate::yoke::{self, Hands};

/// The name the simulator is given for this program.
const PROGRAM: &str = "Sim3X";
/// The lists of variables, and the requests for what is on them.
const FLIGHT: u32 = 1;
const NAMES: u32 = 2;
const AROUND: u32 = 3;
/// The system events, whose numbers are above those of the key events.
const RUNNING: u32 = 101;
const PAUSED: u32 = 102;
/// Aircraft are heard within this distance, metres.
const RADIUS_M: u32 = 74_000;
/// The cameras of the menus begin here; those before belong to a flight. The menu over a flight
/// that is held shows some of the same cameras as the first one, in which no flight has begun.
const MENUS: f64 = 11.0;
/// What comes once a second is this much later than the last frame only when frames are missing,
/// seconds.
const MISSING_S: f64 = 1.0;
/// An aircraft that is slower stands, and has no track, feet per second.
const STANDS_FPS: f64 = 1.5;

/// What is known after a message.
#[derive(Debug, Clone, PartialEq)]
pub enum News {
    /// Nothing about the flight.
    Nothing,
    /// The flight stands still.
    Paused,
    /// Nothing comes, though the simulator is there.
    Silent,
    /// A frame that was flown.
    Record(Box<Record>),
}

/// The conversation with one simulator, from when it is called until it is gone.
#[derive(Debug, Clone)]
pub struct Session {
    flight: List,
    names: List,
    around: List,
    /// What it has been told to do and has not been sent yet.
    orders: Vec<Order>,
    running: bool,
    paused: bool,
    /// A flight has begun, and the simulator has not ended it since.
    in_flight: bool,
    /// Its own autopilot has the controls.
    rival: bool,
    hands: Hands,
    /// Where the servos have put the controls, while they have them.
    moved: Option<Moved>,
    /// The simulator's clock in the last frame.
    clock_s: Option<f64>,
    flown_s: f64,
    named: Values,
    /// The number of the user's aircraft, which it has in what is told of it.
    own: Option<u32>,
    /// The aircraft around, as they were told of last, and those told of since.
    traffic: [Vec<Traffic>; 2],
}

impl Default for Session {
    fn default() -> Self {
        let mut session = Self {
            flight: List::flight(),
            names: List::names(),
            around: List::around(),
            orders: Vec::new(),
            running: false,
            paused: false,
            in_flight: false,
            rival: false,
            hands: Hands::default(),
            moved: None,
            clock_s: None,
            flown_s: 0.0,
            named: Values::default(),
            own: None,
            traffic: [Vec::new(), Vec::new()],
        };
        session.greet();
        session
    }
}

impl Session {
    /// Asks to be let in and for all that is wanted.
    fn greet(&mut self) {
        self.orders.push(Order::open(PROGRAM));
        for (list, variables) in [
            (FLIGHT, &self.flight),
            (NAMES, &self.names),
            (AROUND, &self.around),
        ] {
            let define = |(datum, variable, kind)| Order::define(list, datum, variable, kind);
            self.orders.extend(variables.iter().map(define));
        }
        let moved = (0..)
            .zip(servos::MOVED)
            .map(|(datum, variable)| Order::define(servos::LIST, datum, variable, Kind::Number));
        self.orders.extend(moved);
        let trims = (0..).zip(servos::TRIMMED).map(|(datum, variable)| {
            Order::define(servos::TRIM_LIST, datum, variable, Kind::Number)
        });
        self.orders.extend(trims);
        let mode = Order::define(settings::MODE_LIST, 0, settings::MODE, Kind::Number);
        self.orders.push(mode);
        let events = settings::events();
        self.orders
            .extend(events.map(|(event, name)| Order::name_event(event, name)));
        self.orders.extend(yoke::orders());
        self.orders.extend([
            Order::subscribe(RUNNING, "Sim"),
            Order::subscribe(PAUSED, "Pause_EX1"),
            Order::request(FLIGHT, FLIGHT, Period::SimFrame),
            Order::request(NAMES, NAMES, Period::Second),
        ]);
    }

    /// What is to be sent now.
    pub fn orders(&mut self) -> Vec<Order> {
        std::mem::take(&mut self.orders)
    }

    /// Whether `message` is a frame of the simulator, be it of a flight or of its menus.
    #[must_use]
    pub const fn is_frame(message: &Message) -> bool {
        matches!(message, Message::Data(data) if data.request == FLIGHT)
    }

    /// Whether the flight stands still, as the simulator has said, with the menu over it or
    /// without. The menus before and after a flight are paused too, but have none to go on with.
    #[must_use]
    pub const fn is_paused(&self) -> bool {
        self.in_flight && self.paused
    }

    /// Whether the simulator's clock is seen to go on without a frame: it flies, and nothing is
    /// told of it.
    #[must_use]
    pub fn flies_on(&self) -> bool {
        let clocks = self.named.number(CLOCK).zip(self.clock_s);
        clocks.is_some_and(|(now_s, framed_s)| now_s - framed_s > MISSING_S)
    }

    /// Puts the controls where the servos have them. The simulator's own autopilot is turned
    /// off if it has the ailerons and the elevator too, as two cannot fly.
    pub fn move_controls(&mut self, moved: Moved) {
        if self.rival && moved.yoke.is_some() {
            self.turn_rival_off();
        }
        self.orders.extend(moved.orders());
        self.moved = Some(moved);
    }

    /// Turns the simulator's own autopilot off.
    pub fn turn_rival_off(&mut self) {
        self.orders.extend(settings::autopilot_off());
    }

    /// Lets go of the controls that the servos have, and takes a push of protection back. The trim
    /// stays where the autopilot or the pilot had it.
    pub fn release_controls(&mut self) {
        if let Some(moved) = self.moved.take() {
            self.orders.extend(moved.released());
        }
    }

    /// Where the controls were sent last, unless they were let go of.
    #[must_use]
    pub const fn moved(&self) -> Option<Moved> {
        self.moved
    }

    /// Goes by `message`.
    pub fn take(&mut self, message: Message) -> News {
        match message {
            Message::Event { event, value } => {
                match event {
                    RUNNING => {
                        self.running = value != 0;
                        self.in_flight &= self.running;
                    }
                    PAUSED => self.paused = value != 0,
                    _ => self.hands.take(event, value),
                }
                News::Nothing
            }
            Message::Data(data) => match data.request {
                FLIGHT => self.frame(&data),
                NAMES => {
                    self.named = self.names.read(data.count, &data.values);
                    // It is as good a moment as any, once a second.
                    self.orders
                        .push(Order::request_aircraft(AROUND, AROUND, RADIUS_M));
                    News::Nothing
                }
                AROUND => {
                    self.hear(&data);
                    News::Nothing
                }
                _ => News::Nothing,
            },
            _ => News::Nothing,
        }
    }

    fn frame(&mut self, data: &Data) -> News {
        self.own = Some(data.object);
        let flight = self.flight.read(data.count, &data.values);
        let Some(clock_s) = flight.number(CLOCK) else {
            return News::Nothing;
        };
        self.rival = flight.flag(MASTER);
        let before_s = self.clock_s.replace(clock_s);
        let in_menu = flight.number("CAMERA STATE").is_none_or(|at| at >= MENUS);
        self.in_flight |= self.running && !in_menu;
        if self.is_paused() {
            return News::Paused;
        }
        if !self.running || in_menu {
            return News::Nothing;
        }
        if flight.flag("IS SLEW ACTIVE") {
            return News::Paused;
        }
        let after_s = before_s.map_or(0.0, |before_s| clock_s - before_s);
        if after_s < 0.0 {
            self.flown_s = 0.0;
            self.hands = Hands::default();
        } else {
            self.flown_s += after_s;
        }
        News::Record(Box::new(Record {
            clock_s: Some(self.flown_s),
            yoke: self.hands.yoke(self.flown_s),
            disconnects: self.hands.disconnects(self.flown_s),
            goes_around: self.hands.goes_around(self.flown_s),
            flight,
            names: self.named.clone(),
            traffic: self.traffic[0].clone(),
        }))
    }

    /// Takes one of the aircraft around; with the last of them all are known.
    fn hear(&mut self, data: &Data) {
        let [entry, of] = data.entry;
        let [known, coming] = &mut self.traffic;
        if entry <= 1 {
            coming.clear();
        }
        if self.own.is_some_and(|own| own != data.object) {
            coming.extend(aircraft(
                &self.around.read_in_order(data.count, &data.values),
            ));
        }
        if entry >= of {
            *known = std::mem::take(coming);
        }
    }
}

/// Where an aircraft goes, which in a wind is not where its nose points. One that stands tells
/// its heading.
fn track_deg(values: &Values) -> Option<f64> {
    let east = values.number("VELOCITY WORLD X")?;
    let north = values.number("VELOCITY WORLD Z")?;
    if east.hypot(north) < STANDS_FPS {
        return values.number("PLANE HEADING DEGREES TRUE").map(wrap_360);
    }
    Some(wrap_360(east.atan2(north).to_degrees()))
}

/// The aircraft these values are of. Its altitude is how high it is, and not yet that of its
/// transponder.
fn aircraft(values: &Values) -> Option<Traffic> {
    let number = |name| values.number(name);
    Some(Traffic {
        ident: values.word("ATC ID").unwrap_or_default().to_owned(),
        at: LatLon::new(number("PLANE LATITUDE")?, number("PLANE LONGITUDE")?),
        altitude_ft: number("PLANE ALTITUDE"),
        vs_fpm: number("VELOCITY WORLD Y").unwrap_or_default() * 60.0,
        track_deg: track_deg(values),
        ground_speed_kt: number("GROUND VELOCITY").unwrap_or_default(),
        on_ground: values.flag("SIM ON GROUND"),
        ..Traffic::default()
    })
}
