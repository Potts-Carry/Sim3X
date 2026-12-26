//! What X-Plane's datarefs were in one frame.

use sim3x_avionics::earth::LatLon;
use sim3x_avionics::sensed::Yoke;
use sim3x_cockpit::xplane::yoke::Button;

use crate::datarefs::{BUTTONS, CLOCK, LATITUDE, LONGITUDE, OVERRIDE, PAUSED, REPLAY, all};
use crate::error::RecordError;
use crate::wire;

/// How many records a second X-Plane is asked for. It sends one with the first frame that is
/// late enough after the last record, and so fewer than it is asked for: 12.4.4, held to 60
/// frames a second and asked for 60 records, sent 30. Asked for this many it sent one with
/// every frame at 60 and 75 frames a second and with 88 of 90, and 110 a second at 210.
const PER_S: u32 = 150;

/// The datagrams that ask X-Plane for a record a frame, in the order of their numbers. It is
/// to be given some of them at a time: it takes about 140 a frame, and loses what comes faster
/// than it reads.
#[must_use]
pub fn requests() -> Vec<Vec<u8>> {
    ask(PER_S)
}

/// The datagrams that end it.
#[must_use]
pub fn silences() -> Vec<Vec<u8>> {
    ask(0)
}

fn ask(per_s: u32) -> Vec<Vec<u8>> {
    let numbered = all().into_iter().enumerate();
    numbered
        .map(|(index, path)| wire::ask(&path, index, per_s))
        .collect()
}

/// What X-Plane's datarefs were in one frame.
#[derive(Debug, Clone, PartialEq)]
pub struct Record {
    paths: Vec<String>,
    values: Vec<f32>,
    /// The time on the clock of this computer, seconds from 1970.
    today_s: f64,
    /// What was held on the yoke in records before this one that the avionics never had.
    passed_over: Pressed,
}

/// The buttons of X-Plane's aircraft that were held at some time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Pressed {
    /// Those on the yoke.
    pub yoke: Yoke,
    /// The one for a takeoff or a go-around.
    pub goes_around: bool,
}

impl Record {
    /// Reads the `datagram` X-Plane sent. X-Plane knows the day and not the year, which is
    /// taken from `today_s`, the time in seconds from 1970.
    ///
    /// # Errors
    ///
    /// Returns [`RecordError`] when it is not all that was asked for. Nothing of it can be used
    /// then, since the rest would be of another moment.
    pub fn read(datagram: &[u8], today_s: f64) -> Result<Self, RecordError> {
        let length = datagram.len();
        let sent = wire::values(datagram).ok_or(RecordError::Foreign { length })?;
        let paths = all();
        let mut found: Vec<Option<f32>> = vec![None; paths.len()];
        for (index, value) in sent {
            if let Some(place) = found.get_mut(index) {
                *place = Some(value);
            }
        }
        let missing: Vec<usize> = (0..)
            .zip(&found)
            .filter_map(|(index, value)| value.is_none().then_some(index))
            .collect();
        if !missing.is_empty() {
            return Err(RecordError::Incomplete { missing });
        }
        Ok(Self {
            paths,
            values: found.into_iter().flatten().collect(),
            today_s,
            passed_over: Pressed::default(),
        })
    }

    /// Adds the buttons that were `pressed` in records passed over before this one.
    #[must_use]
    pub const fn after_passing_over(mut self, pressed: Pressed) -> Self {
        self.passed_over = pressed;
        self
    }

    /// How long the flight has lasted, seconds.
    #[must_use]
    pub fn clock_s(&self) -> Option<f64> {
        self.number(CLOCK)
    }

    /// Where the aircraft is.
    #[must_use]
    pub fn at(&self) -> Option<LatLon> {
        Some(LatLon::new(self.number(LATITUDE)?, self.number(LONGITUDE)?))
    }

    /// The simulation stands still.
    #[must_use]
    pub fn is_paused(&self) -> bool {
        self.flag(PAUSED)
    }

    /// What is told is of the past, which the crew looks at again.
    #[must_use]
    pub fn is_replay(&self) -> bool {
        self.flag(REPLAY)
    }

    /// X-Plane takes the servos from outside.
    #[must_use]
    pub fn has_servos(&self) -> bool {
        self.flag(OVERRIDE)
    }

    /// The buttons held on the yoke in X-Plane's aircraft, or in a record that was [passed
    /// over](Self::after_passing_over). Of the two ways of the trim switch the later counts. The
    /// plugin tells of them; without it none is held.
    #[must_use]
    pub fn yoke(&self) -> Yoke {
        let trim = i8::from(self.holds(Button::NoseUp)) - i8::from(self.holds(Button::NoseDown));
        Yoke {
            disconnect: self.holds(Button::Disconnect) || self.passed_over.yoke.disconnect,
            trim: if trim == 0 {
                self.passed_over.yoke.trim
            } else {
                trim
            },
        }
    }

    /// The button for a takeoff or a go-around is held in X-Plane's aircraft, as the plugin
    /// tells, or was in a record passed over.
    #[must_use]
    pub fn goes_around(&self) -> bool {
        self.holds(Button::GoAround) || self.passed_over.goes_around
    }

    /// All the buttons that the plugin tells of, in this record or in those passed over.
    #[must_use]
    pub fn pressed(&self) -> Pressed {
        Pressed {
            yoke: self.yoke(),
            goes_around: self.goes_around(),
        }
    }

    fn holds(&self, button: Button) -> bool {
        let told = self.number(BUTTONS).unwrap_or_default() as u8;
        told & button.number() != 0
    }

    pub(crate) const fn today_s(&self) -> f64 {
        self.today_s
    }

    /// The number at `path`, if it is one.
    pub(crate) fn number(&self, path: &str) -> Option<f64> {
        let index = self.paths.iter().position(|sent| sent == path)?;
        let number = f64::from(*self.values.get(index)?);
        number.is_finite().then_some(number)
    }

    /// Whether the dataref at `path` is set.
    pub(crate) fn flag(&self, path: &str) -> bool {
        self.number(path).is_some_and(|number| number != 0.0)
    }
}
