//! What is set on the panel for equipment the simulator has too.

use sim3x_avionics::Suite;
use sim3x_avionics::suite::radios::{AudioSource, Heard, Operation};

use crate::variables::Record;
use crate::wire::{BELOW, HIGHEST, Order};

/// The simulator lets the identification pulse last eighteen seconds from when it is told,
/// which is how long the avionics' own does. It is told while more than this is left of
/// theirs, seconds.
const IDENT_FROM_S: f64 = 17.0;
/// The altimeter's event counts sixteenths of a hectopascal, of which so many are an inch of
/// mercury.
const SIXTEENTHS_IN_INHG: f64 = 33.863_89 * 16.0;
/// Two settings of the altimeter that differ less are the same, inches of mercury.
const SAME_INHG: f64 = 0.003;

/// The radios: the variable that says how one is set, and the event that sets it, whose value
/// is in hertz.
const RADIOS: [(&str, &str); 8] = [
    ("COM ACTIVE FREQUENCY:1", "COM_RADIO_SET_HZ"),
    ("COM STANDBY FREQUENCY:1", "COM_STBY_RADIO_SET_HZ"),
    ("COM ACTIVE FREQUENCY:2", "COM2_RADIO_SET_HZ"),
    ("COM STANDBY FREQUENCY:2", "COM2_STBY_RADIO_SET_HZ"),
    ("NAV ACTIVE FREQUENCY:1", "NAV1_RADIO_SET_HZ"),
    ("NAV STANDBY FREQUENCY:1", "NAV1_STBY_SET_HZ"),
    ("NAV ACTIVE FREQUENCY:2", "NAV2_RADIO_SET_HZ"),
    ("NAV STANDBY FREQUENCY:2", "NAV2_STBY_SET_HZ"),
];
/// Chooses the radio that is talked on, counted from none.
const TALK: &str = "PILOT_TRANSMITTER_SET";
/// Whether a radio is talked on.
const TALKED_ON: [&str; 2] = ["COM TRANSMIT:1", "COM TRANSMIT:2"];
/// Whether each radio is listened to, and the event that says so.
const LISTENED: [(&str, &str); 2] = [
    ("COM RECEIVE:1", "COM1_RECEIVE_SELECT"),
    ("COM RECEIVE:2", "COM2_RECEIVE_SELECT"),
];
/// How loud each radio is, and the events that make it louder and quieter by a step. The event
/// that sets a volume takes a share of one, and what is sent with an event is a whole number.
const VOLUMES: [(&str, [&str; 2]); 2] = [
    ("COM VOLUME:1", ["COM1_VOLUME_INC", "COM1_VOLUME_DEC"]),
    ("COM VOLUME:2", ["COM2_VOLUME_INC", "COM2_VOLUME_DEC"]),
];
/// Such a step, percent.
const VOLUME_STEP: f64 = 2.0;
/// Two volumes that differ by no more are the same, percent: a step would bring them no nearer.
const SAME_VOLUME: f64 = VOLUME_STEP / 2.0 + 0.01;
const CODE: &str = "XPNDR_SET";
const IDENT: &str = "XPNDR_IDENT_ON";
const ALTIMETER: &str = "KOHLSMAN_SET";
/// Turns the simulator's own autopilot off.
const AUTOPILOT_OFF: &str = "AUTOPILOT_OFF";
/// The events that are sent, which are numbered by their places here.
const EVENTS: [&str; 11] = [
    CODE,
    IDENT,
    ALTIMETER,
    AUTOPILOT_OFF,
    TALK,
    LISTENED[0].1,
    LISTENED[1].1,
    VOLUMES[0].1[0],
    VOLUMES[0].1[1],
    VOLUMES[1].1[0],
    VOLUMES[1].1[1],
];
/// The list with the mode of the transponder on it, which has no event.
pub(crate) const MODE_LIST: u32 = 5;
pub(crate) const MODE: (&str, &str) = ("TRANSPONDER STATE:1", "number");

/// The names of all events that are sent.
pub(crate) fn events() -> impl Iterator<Item = (u32, &'static str)> {
    let radios = RADIOS.iter().map(|(_, event)| *event);
    (0_u32..).zip(radios.chain(EVENTS))
}

fn event(name: &str, value: u32, priority: u32) -> Option<Order> {
    let (number, name) = events().find(|(_, known)| *known == name)?;
    Some(Order::send_event(number, name, value, priority))
}

/// The radios and who listens to them, the transponder and the altimeter as the panel sets them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Settings {
    /// Of each of [`RADIOS`], kilohertz.
    khz: [u32; 8],
    /// The communication radio the pilot talks on.
    talks_on: Option<u8>,
    /// How loud each communication radio is in the pilot's headset, zero to one, if it is there.
    com: [Option<f32>; 2],
    /// The code, in octal.
    code: u16,
    /// The simulator's number for how the transponder answers.
    pub(crate) mode: f64,
    ident: bool,
    baro_inhg: f64,
}

impl Settings {
    /// The settings of `suite`.
    #[must_use]
    pub fn of(suite: &Suite) -> Self {
        let (radios, sensed) = (&suite.radios, &suite.sensed);
        let ([com1, com2], [nav1, nav2]) = (&radios.com, &radios.nav);
        let transponder = &radios.transponder;
        let [pilot, ..] = suite.audio_mix().headsets;
        let level = |radio| {
            let mut hears = pilot.hears.iter();
            let heard = hears.find(|heard| heard.source == AudioSource::Com(radio));
            heard.map(Heard::level)
        };
        Self {
            khz: [
                com1.active_khz,
                com1.standby_khz,
                com2.active_khz,
                com2.standby_khz,
                nav1.active_khz,
                nav1.standby_khz,
                nav2.active_khz,
                nav2.standby_khz,
            ],
            talks_on: pilot.talks_on,
            com: [level(0), level(1)],
            code: transponder.code,
            mode: mode(transponder.answers_as(sensed)),
            ident: transponder.ident_s > IDENT_FROM_S && !sensed.units.transponder_mute,
            baro_inhg: suite.selections.baro_inhg,
        }
    }

    /// The orders that set what `record` shows to be set otherwise, or not at all.
    #[must_use]
    pub fn orders(&self, record: &Record) -> Vec<Order> {
        let is = |name: &str| record.flight.number(name);
        let mut orders = Vec::new();
        for ((name, tune), khz) in RADIOS.iter().zip(self.khz) {
            if is(name).is_none_or(|is| is.round() != f64::from(khz)) {
                orders.extend(event(tune, khz.saturating_mul(1_000), HIGHEST));
            }
        }
        orders.extend(self.headset(record));
        orders.extend(self.volumes(record));
        if is("TRANSPONDER CODE:1").is_none_or(|is| is != decimal(self.code)) {
            orders.extend(event(CODE, coded(self.code), HIGHEST));
        }
        if is("TRANSPONDER STATE:1").is_none_or(|is| is != self.mode) {
            orders.push(Order::set(MODE_LIST, &[self.mode], MODE.0));
        }
        if self.ident && !record.flight.flag("TRANSPONDER IDENT:1") {
            orders.extend(event(IDENT, 0, HIGHEST));
        }
        let baro = is("KOHLSMAN SETTING HG:1");
        if baro.is_none_or(|is| (is - self.baro_inhg).abs() > SAME_INHG) {
            let sixteenths = (self.baro_inhg * SIXTEENTHS_IN_INHG).round();
            orders.extend(event(ALTIMETER, sixteenths as u32, HIGHEST));
        }
        orders
    }

    /// The orders that have the simulator's pilot talk and listen on the same radios. An
    /// aircraft that does not tell of a radio has no choice of it.
    fn headset(&self, record: &Record) -> Vec<Order> {
        let is = |name: &str| record.flight.number(name).map(|is| is != 0.0);
        let talked_on = self.talks_on.and_then(|radio| {
            let is_chosen = is(TALKED_ON.get(usize::from(radio))?)?;
            (!is_chosen).then(|| event(TALK, u32::from(radio), HIGHEST))?
        });
        let listened = LISTENED.iter().zip(self.com.map(|level| level.is_some()));
        let listened = listened.filter_map(|((name, choose), listens)| {
            (is(name)? != listens).then(|| event(choose, u32::from(listens), HIGHEST))?
        });
        talked_on.into_iter().chain(listened).collect()
    }

    /// The steps that make the simulator's radios as loud as those in the headset. One that is
    /// not listened to, or whose volume the aircraft does not tell, stays as it is.
    fn volumes(&self, record: &Record) -> Vec<Order> {
        let step = |((name, [up, down]), level): (&(&str, [&str; 2]), Option<f32>)| {
            let louder = f64::from(level?) * 100.0 - record.flight.number(name)?;
            if louder.abs() <= SAME_VOLUME {
                return None;
            }
            let order = event(if louder > 0.0 { up } else { down }, 0, HIGHEST)?;
            let steps = (louder.abs() / VOLUME_STEP).round() as usize;
            Some(std::iter::repeat_n(order, steps))
        };
        let volumes = VOLUMES.iter().zip(self.com);
        volumes.filter_map(step).flatten().collect()
    }
}

/// The order that turns the simulator's own autopilot off. It is the pilot's disconnect too,
/// which is listened to with the highest priority: below that, this one is not taken for it.
pub(crate) fn autopilot_off() -> Option<Order> {
    event(AUTOPILOT_OFF, 0, BELOW)
}

/// The simulator's number for how a transponder answers.
const fn mode(operation: Operation) -> f64 {
    match operation {
        Operation::Standby => 1.0,
        Operation::On => 3.0,
        Operation::Altitude => 4.0,
        Operation::Ground => 5.0,
    }
}

fn digits(code: u16) -> impl Iterator<Item = u16> {
    [9, 6, 3, 0]
        .into_iter()
        .map(move |shift| (code >> shift) & 0o7)
}

/// The number whose decimal digits are the octal ones of `code`, which is how the simulator
/// tells a code.
fn decimal(code: u16) -> f64 {
    digits(code).fold(0.0, |number, digit| number * 10.0 + f64::from(digit))
}

/// The number whose hexadecimal digits are the octal ones of `code`, which is how the
/// simulator is told a code.
fn coded(code: u16) -> u32 {
    digits(code).fold(0, |number, digit| (number << 4) | u32::from(digit))
}
