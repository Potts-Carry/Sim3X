//! What X-Plane's datarefs were in one frame.

use sim3x_avionics::earth::LatLon;

use crate::datarefs::{CLOCK, LATITUDE, LONGITUDE, OVERRIDE, PAUSED, REPLAY, all};
use crate::error::RecordError;
use crate::wire;

/// Asked for this often a second, X-Plane sends a record with every frame while it draws fewer.
const PER_S: u32 = 60;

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
        })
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
