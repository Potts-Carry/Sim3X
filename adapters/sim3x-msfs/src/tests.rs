//! Frames as the simulator sends them, and what the avionics get from them.

mod flying;
mod pushed;
mod reading;
mod setting;

use std::collections::BTreeMap;

use crate::variables::{List, Record};
use crate::wire::{Data, Kind, Message};
use crate::{News, Session};

/// The number the simulator gave the user's aircraft when it was asked.
const OWN: u32 = 540_672;

/// The variables of an aircraft; those not named are ones it does not have.
#[derive(Debug, Clone, Default)]
struct Aircraft {
    numbers: BTreeMap<String, f64>,
    words: BTreeMap<String, String>,
    /// Its number, if it is not the user's.
    object: Option<u32>,
}

impl Aircraft {
    /// A Cessna in a left turn over Delaware, as the simulator tells of it: pitch is counted
    /// nose down, and bank to the left.
    fn flying() -> Self {
        let mut aircraft = Self::default();
        for (name, value) in [
            ("SIMULATION TIME", 81.25),
            ("ABSOLUTE TIME", 63_913_512_005.0),
            ("PLANE PITCH DEGREES", -2.5),
            ("PLANE BANK DEGREES", 10.0),
            ("PLANE HEADING DEGREES MAGNETIC", 57.0),
            ("TURN INDICATOR RATE", -1.9),
            ("G FORCE", 1.02),
            ("AIRSPEED INDICATED", 104.0),
            ("PRESSURE ALTITUDE", 3_450.0),
            ("VERTICAL SPEED", 300.0),
            ("AMBIENT TEMPERATURE", 8.5),
            ("GPS POSITION LAT", 39.1295),
            ("GPS POSITION LON", -75.4660),
            ("GPS POSITION ALT", 3_520.0),
            ("GPS GROUND SPEED", 112.0),
            ("GPS GROUND TRUE TRACK", 41.0),
            ("VELOCITY WORLD Y", 5.0),
            ("SIM ON GROUND", 0.0),
            ("GENERAL ENG RPM:1", 2_310.0),
            ("FUEL RIGHT QUANTITY", 19.5),
            ("AILERON POSITION", 0.02),
            ("ELEVATOR POSITION", -0.05),
            ("ELEVATOR TRIM POSITION", 3.0),
            ("ELEVATOR TRIM UP LIMIT", 20.0),
            ("ELEVATOR TRIM DOWN LIMIT", 15.0),
            ("TRAILING EDGE FLAPS LEFT ANGLE", 10.0),
            ("CAMERA STATE", 2.0),
        ] {
            aircraft.set(name, value);
        }
        aircraft
    }

    fn set(&mut self, name: &str, value: f64) {
        self.numbers.insert(name.to_owned(), value);
    }

    /// The message with those variables on `list` that the aircraft has.
    fn message(&self, request: u32, list: &List, entry: [u32; 2]) -> Message {
        let (mut count, mut values) = (0_u32, Vec::new());
        for (datum, (name, _), kind) in list.iter() {
            let bytes = match kind {
                Kind::Number => self.numbers.get(name).map(|n| n.to_le_bytes().to_vec()),
                Kind::Text => self.words.get(name).map(|word| {
                    let mut field = word.as_bytes().to_vec();
                    field.resize(kind.length(), 0);
                    field
                }),
            };
            if let Some(bytes) = bytes {
                values.extend(datum.to_le_bytes());
                values.extend(bytes);
                count = count.wrapping_add(1);
            }
        }
        Message::Data(Data {
            request,
            object: self.object.unwrap_or(OWN),
            entry,
            count,
            values,
        })
    }

    /// The message of this aircraft as one of those around. The simulator tells all that was
    /// asked for there, without numbers, and zero for what the aircraft has not.
    fn around(&self, entry: [u32; 2]) -> Message {
        let mut values = Vec::new();
        for (_, (name, _), kind) in List::around().iter() {
            match kind {
                Kind::Number => {
                    let number = self.numbers.get(name).copied().unwrap_or_default();
                    values.extend(number.to_le_bytes());
                }
                Kind::Text => {
                    let word = self.words.get(name).cloned().unwrap_or_default();
                    let mut field = word.into_bytes();
                    field.resize(kind.length(), 0);
                    values.extend(field);
                }
            }
        }
        Message::Data(Data {
            request: 3,
            object: self.object.unwrap_or(OWN),
            entry,
            count: 10,
            values,
        })
    }

    /// The first frame of a flight with this aircraft.
    fn record(&self) -> Record {
        let mut session = begun();
        session.take(self.message(2, &List::names(), [1, 1]));
        match session.take(self.frame()) {
            News::Record(record) => *record,
            other => panic!("{other:?}"),
        }
    }

    fn frame(&self) -> Message {
        self.message(1, &List::flight(), [1, 1])
    }
}

const fn event(event: u32, value: u32) -> Message {
    Message::Event { event, value }
}

/// A conversation in which a flight has begun.
fn begun() -> Session {
    let mut session = Session::default();
    session.take(event(101, 1));
    session
}
