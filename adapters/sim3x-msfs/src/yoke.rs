//! The buttons on the yoke of the simulator's aircraft.
//!
//! The simulator has no variables for them. What they do there is a key event each, and it
//! tells of every one that comes to it, from whatever hardware. It keeps them: the trim moves
//! as ever, and its own autopilot is off already.

use sim3x_avionics::sensed::Yoke;

use crate::wire::{HIGHEST, Order};

/// The group of events that are listened to.
const GROUP: u32 = 1;
/// Their numbers begin here, above all others.
const FIRST: u32 = 201;
/// An event tells that a button went down and never that it came up, and is sent again and
/// again while one is held. The button counts as held for so long after each, seconds.
const HELD_S: f64 = 0.3;
/// An event of the disconnect within so many seconds of the one before is of the same press.
/// A keyboard repeats a key for the first time after a quarter of a second to a whole one,
/// and an alert that such a repeat silences would hardly have been heard.
const SAME_PRESS_S: f64 = 1.0;

/// A button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Button {
    Disconnect,
    /// The trim switch, toward nose up or nose down.
    Trim(i8),
    /// The one for a takeoff or a go-around.
    GoAround,
}

/// The event that carries whether to disconnect in its value.
const DISENGAGE_SET: &str = "AUTOPILOT_DISENGAGE_SET";
/// The events. An axis for the trim is a wheel, and no switch.
const EVENTS: [(&str, Button); 6] = [
    ("AUTOPILOT_OFF", Button::Disconnect),
    (DISENGAGE_SET, Button::Disconnect),
    ("AUTOPILOT_DISENGAGE_TOGGLE", Button::Disconnect),
    ("ELEV_TRIM_UP", Button::Trim(1)),
    ("ELEV_TRIM_DN", Button::Trim(-1)),
    ("AUTO_THROTTLE_TO_GA", Button::GoAround),
];

/// What asks the simulator to tell of the buttons, before anybody else can take an event
/// away, and without taking one from anybody.
pub(crate) fn orders() -> impl Iterator<Item = Order> {
    let numbered = || (FIRST..).zip(EVENTS);
    let named = numbered().map(|(event, (name, _))| Order::name_event(event, name));
    let heard = numbered().map(|(event, (name, _))| Order::hear_event(GROUP, event, name));
    named
        .chain(heard)
        .chain([Order::rank_group(GROUP, HIGHEST)])
}

/// A press, and until when it counts in the time of the flight, seconds. One that no frame has
/// come after yet has no such time, so that none is missed.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Press<T> {
    what: T,
    until_s: Option<f64>,
}

impl<T: Copy> Press<T> {
    const fn new(what: T) -> Option<Self> {
        Some(Self {
            what,
            until_s: None,
        })
    }

    /// What is held in the frame at `flown_s`; the press is forgotten once it is over.
    fn at(press: &mut Option<Self>, flown_s: f64) -> Option<T> {
        Self::lasting(press, flown_s, HELD_S)
    }

    /// The same of a press that counts for `held_s`.
    fn lasting(press: &mut Option<Self>, flown_s: f64, held_s: f64) -> Option<T> {
        let until_s = press.as_mut()?.until_s.get_or_insert(flown_s + held_s);
        if flown_s > *until_s {
            *press = None;
        }
        press.map(|press| press.what)
    }
}

/// The hands on the yoke, by the events that came.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct Hands {
    disconnect: Option<Press<()>>,
    /// The last event of the disconnect, for as long as another is of the same press.
    same_press: Option<Press<()>>,
    trim: Option<Press<i8>>,
    go_around: Option<Press<()>>,
}

impl Hands {
    /// Goes by the event numbered `event` if it is one of the yoke's.
    pub(crate) fn take(&mut self, event: u32, value: u32) {
        let known = (FIRST..).zip(EVENTS).find(|(number, _)| *number == event);
        match known {
            Some((_, (DISENGAGE_SET, _))) if value == 0 => {}
            Some((_, (_, Button::Disconnect))) => {
                self.disconnect = Press::new(());
                self.same_press = Press::new(());
            }
            Some((_, (_, Button::Trim(toward)))) => self.trim = Press::new(toward),
            Some((_, (_, Button::GoAround))) => self.go_around = Press::new(()),
            None => {}
        }
    }

    /// What is held in the frame at `flown_s`.
    pub(crate) fn yoke(&mut self, flown_s: f64) -> Yoke {
        Yoke {
            disconnect: Press::at(&mut self.disconnect, flown_s).is_some(),
            trim: Press::at(&mut self.trim, flown_s).unwrap_or_default(),
        }
    }

    /// Whether a press of the disconnect goes on in that frame, or may go on.
    pub(crate) fn disconnects(&mut self, flown_s: f64) -> bool {
        Press::lasting(&mut self.same_press, flown_s, SAME_PRESS_S).is_some()
    }

    /// Whether the button for a go-around is held in that frame.
    pub(crate) fn goes_around(&mut self, flown_s: f64) -> bool {
        Press::at(&mut self.go_around, flown_s).is_some()
    }
}
