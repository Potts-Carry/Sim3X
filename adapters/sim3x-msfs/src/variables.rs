//! The simulation variables that are asked for, and what they were in one frame.
//!
//! The simulator sends each value after the number the variable has here, and leaves out a
//! variable it does not know. Such a one is then missing, where a zero would look like a
//! reading.

use std::collections::BTreeMap;

use sim3x_avionics::earth::LatLon;
use sim3x_avionics::sensed::{Traffic, Yoke};

use crate::wire::{Kind, Reader};

/// The time the simulation has run, seconds. It hurries with the simulation.
pub(crate) const CLOCK: &str = "SIMULATION TIME";
/// Whether its own autopilot is on.
pub(crate) const MASTER: &str = "AUTOPILOT MASTER";
const LATITUDE: &str = "GPS POSITION LAT";
const LONGITUDE: &str = "GPS POSITION LON";
/// Where the trim of the ailerons stands, zero in an aircraft that has none.
pub(crate) const AILERON_TRIM: &str = "AILERON TRIM PCT";

/// A variable and the unit it is asked for in.
pub(crate) type Variable = (&'static str, &'static str);

/// What is asked of the user's aircraft with every frame.
pub(crate) const FLIGHT: [Variable; 51] = [
    (CLOCK, "seconds"),
    ("ABSOLUTE TIME", "seconds"),
    ("PLANE PITCH DEGREES", "degrees"),
    ("PLANE BANK DEGREES", "degrees"),
    ("PLANE HEADING DEGREES MAGNETIC", "degrees"),
    ("ATTITUDE INDICATOR PITCH DEGREES", "degrees"),
    ("ATTITUDE INDICATOR BANK DEGREES", "degrees"),
    ("HEADING INDICATOR", "degrees"),
    ("TURN INDICATOR RATE", "degrees per second"),
    ("ACCELERATION BODY X", "feet per second squared"),
    ("G FORCE", "gforce"),
    ("AIRSPEED INDICATED", "knots"),
    ("AIRSPEED TRUE", "knots"),
    ("INCIDENCE ALPHA", "degrees"),
    ("ZERO LIFT ALPHA", "degrees"),
    ("STALL ALPHA", "degrees"),
    ("PRESSURE ALTITUDE", "feet"),
    ("VERTICAL SPEED", "feet per minute"),
    ("AMBIENT TEMPERATURE", "celsius"),
    ("AMBIENT PRESSURE", "inches of mercury"),
    ("MAGVAR", "degrees"),
    (LATITUDE, "degrees"),
    (LONGITUDE, "degrees"),
    ("GPS POSITION ALT", "feet"),
    ("GPS GROUND SPEED", "knots"),
    ("GPS GROUND TRUE TRACK", "degrees"),
    ("VELOCITY WORLD Y", "feet per second"),
    ("SIM ON GROUND", "bool"),
    ("MARKER BEACON STATE", "number"),
    ("TRAILING EDGE FLAPS LEFT ANGLE", "degrees"),
    ("GENERAL ENG RPM:1", "rpm"),
    ("ENG MANIFOLD PRESSURE:1", "inches of mercury"),
    ("ENG FUEL FLOW GPH:1", "gallons per hour"),
    ("GENERAL ENG FUEL PRESSURE:1", "psi"),
    ("ENG OIL PRESSURE:1", "psi"),
    ("ENG OIL TEMPERATURE:1", "fahrenheit"),
    ("ENG CYLINDER HEAD TEMPERATURE:1", "fahrenheit"),
    ("ENG EXHAUST GAS TEMPERATURE:1", "fahrenheit"),
    ("FUEL LEFT QUANTITY", "gallons"),
    ("FUEL RIGHT QUANTITY", "gallons"),
    ("ELECTRICAL BUS VOLTAGE:1", "volts"),
    ("ELECTRICAL BATTERY LOAD", "amperes"),
    ("AILERON POSITION", "position"),
    ("ELEVATOR POSITION", "position"),
    (AILERON_TRIM, "percent over 100"),
    ("ELEVATOR TRIM POSITION", "degrees"),
    ("ELEVATOR TRIM UP LIMIT", "degrees"),
    ("ELEVATOR TRIM DOWN LIMIT", "degrees"),
    (MASTER, "bool"),
    ("IS SLEW ACTIVE", "bool"),
    ("CAMERA STATE", "number"),
];
/// The same of each of the two navigation receivers.
const RECEIVER: [Variable; 9] = [
    ("NAV HAS NAV", "bool"),
    ("NAV HAS LOCALIZER", "bool"),
    ("NAV RADIAL", "degrees"),
    ("NAV LOCALIZER", "degrees"),
    ("NAV RADIAL ERROR", "degrees"),
    ("NAV GS FLAG", "bool"),
    ("NAV GLIDE SLOPE ERROR", "degrees"),
    ("NAV HAS DME", "bool"),
    ("NAV DME", "nautical miles"),
];
/// The same of the radios, for which the panel says how they are set.
const RADIOS: [Variable; 18] = [
    ("COM ACTIVE FREQUENCY:1", "kilohertz"),
    ("COM STANDBY FREQUENCY:1", "kilohertz"),
    ("COM ACTIVE FREQUENCY:2", "kilohertz"),
    ("COM STANDBY FREQUENCY:2", "kilohertz"),
    ("NAV ACTIVE FREQUENCY:1", "kilohertz"),
    ("NAV STANDBY FREQUENCY:1", "kilohertz"),
    ("NAV ACTIVE FREQUENCY:2", "kilohertz"),
    ("NAV STANDBY FREQUENCY:2", "kilohertz"),
    ("COM TRANSMIT:1", "bool"),
    ("COM TRANSMIT:2", "bool"),
    ("COM RECEIVE:1", "bool"),
    ("COM RECEIVE:2", "bool"),
    ("COM VOLUME:1", "percent"),
    ("COM VOLUME:2", "percent"),
    ("TRANSPONDER CODE:1", "number"),
    ("TRANSPONDER STATE:1", "number"),
    ("TRANSPONDER IDENT:1", "bool"),
    ("KOHLSMAN SETTING HG:1", "inches of mercury"),
];
/// What is asked of every aircraft around.
const AROUND: [Variable; 9] = [
    ("PLANE LATITUDE", "degrees"),
    ("PLANE LONGITUDE", "degrees"),
    ("PLANE ALTITUDE", "feet"),
    ("VELOCITY WORLD Y", "feet per second"),
    ("VELOCITY WORLD X", "feet per second"),
    ("VELOCITY WORLD Z", "feet per second"),
    ("PLANE HEADING DEGREES TRUE", "degrees"),
    ("GROUND VELOCITY", "knots"),
    ("SIM ON GROUND", "bool"),
];

/// The variable `name` of navigation receiver `index`, counted from zero.
pub(crate) fn receiver(index: usize, name: &str) -> String {
    format!("{name}:{}", index + 1)
}

/// The variables on one list, each with its number there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct List(Vec<(String, &'static str, Kind)>);

impl List {
    fn of(numbers: impl IntoIterator<Item = (String, &'static str)>) -> Self {
        let numbers = numbers.into_iter();
        Self(
            numbers
                .map(|(name, unit)| (name, unit, Kind::Number))
                .collect(),
        )
    }

    /// What is sent with every frame.
    pub(crate) fn flight() -> Self {
        let own = FLIGHT.iter().chain(&RADIOS);
        let own = own.map(|(name, unit)| ((*name).to_owned(), *unit));
        let receivers = (0..2).flat_map(|n| RECEIVER.map(|(name, unit)| (receiver(n, name), unit)));
        Self::of(own.chain(receivers))
    }

    /// What has a name, and is sent once a second. The clock comes with it, by which one that
    /// sends no frames is seen to fly on.
    pub(crate) fn names() -> Self {
        let names = ["TITLE", "NAV IDENT:1", "NAV IDENT:2"];
        let mut list = Self(names.map(|name| (name.to_owned(), "", Kind::Text)).into());
        list.0.push((CLOCK.to_owned(), "seconds", Kind::Number));
        list
    }

    /// What is asked of the aircraft around.
    pub(crate) fn around() -> Self {
        let mut list = Self::of(AROUND.map(|(name, unit)| (name.to_owned(), unit)));
        list.0.push(("ATC ID".to_owned(), "", Kind::Text));
        list
    }

    /// The variables with their numbers.
    pub(crate) fn iter(&self) -> impl Iterator<Item = (u32, (&str, &str), Kind)> {
        let numbered = (0_u32..).zip(&self.0);
        numbered.map(|(n, (name, unit, kind))| (n, (name.as_str(), *unit), *kind))
    }

    /// Reads `count` values, each after the number of its variable. Those after one that
    /// cannot be read are missing.
    pub(crate) fn read(&self, count: u32, values: &[u8]) -> Values {
        let mut reader = Reader(values);
        let mut read = Values::default();
        for _ in 0..count {
            let Some((name, _, kind)) = reader.number().and_then(|n| self.0.get(n as usize)) else {
                break;
            };
            if read.take(&mut reader, name, *kind).is_none() {
                break;
            }
        }
        read
    }

    /// Reads `count` values that come without numbers, in the order of the list: so the
    /// simulator tells of the aircraft around, for whom numbers cannot be asked. Nothing is
    /// read when they are not as many as were asked for, as nobody knows then which is which.
    pub(crate) fn read_in_order(&self, count: u32, values: &[u8]) -> Values {
        let mut reader = Reader(values);
        let mut read = Values::default();
        if usize::try_from(count) == Ok(self.0.len()) {
            for (name, _, kind) in &self.0 {
                if read.take(&mut reader, name, *kind).is_none() {
                    break;
                }
            }
        }
        read
    }
}

/// The values of the variables on a list, by their names.
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Values {
    numbers: BTreeMap<String, f64>,
    words: BTreeMap<String, String>,
}

impl Values {
    /// Takes the value of `name` from `reader`, if it has one.
    fn take(&mut self, reader: &mut Reader<'_>, name: &str, kind: Kind) -> Option<()> {
        match kind {
            Kind::Number => {
                self.numbers.insert(name.to_owned(), reader.real()?);
            }
            Kind::Text => {
                self.words
                    .insert(name.to_owned(), reader.text(kind.length())?);
            }
        }
        Some(())
    }

    /// The number `name` has, if the aircraft has the variable.
    pub(crate) fn number(&self, name: &str) -> Option<f64> {
        let number = self.numbers.get(name).copied();
        number.filter(|number| number.is_finite())
    }

    /// Whether the variable `name` is set.
    pub(crate) fn flag(&self, name: &str) -> bool {
        self.number(name).is_some_and(|number| number != 0.0)
    }

    /// The word `name` has, unless it is empty.
    pub(crate) fn word(&self, name: &str) -> Option<&str> {
        let word = self.words.get(name)?.trim();
        (!word.is_empty()).then_some(word)
    }
}

/// What the simulator told in one frame.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Record {
    pub(crate) clock_s: Option<f64>,
    pub(crate) flight: Values,
    pub(crate) names: Values,
    pub(crate) traffic: Vec<Traffic>,
    pub(crate) yoke: Yoke,
    pub(crate) disconnects: bool,
    pub(crate) goes_around: bool,
}

impl Record {
    /// How long this flight has gone on, seconds.
    #[must_use]
    pub const fn clock_s(&self) -> Option<f64> {
        self.clock_s
    }

    /// The buttons held on the yoke in the simulator's aircraft.
    #[must_use]
    pub const fn yoke(&self) -> Yoke {
        self.yoke
    }

    /// A press of the disconnect goes on. That lasts longer than the button counts as held,
    /// so that an event which the simulator repeats late is no second press.
    #[must_use]
    pub const fn disconnects(&self) -> bool {
        self.disconnects
    }

    /// The button for a takeoff or a go-around is held in the simulator's aircraft.
    #[must_use]
    pub const fn goes_around(&self) -> bool {
        self.goes_around
    }

    /// Whether the simulator's own autopilot is on.
    #[must_use]
    pub fn has_rival(&self) -> bool {
        self.flight.flag(MASTER)
    }

    /// Where the aircraft is.
    #[must_use]
    pub fn at(&self) -> Option<LatLon> {
        let number = |name| self.flight.number(name);
        Some(LatLon::new(number(LATITUDE)?, number(LONGITUDE)?))
    }
}
