//! A position as it is written.

use core::fmt;

use sim3x_lines::{Latitude, Longitude};

use crate::units::PositionFormat;

/// A latitude or a longitude as it is written.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WrittenAngle {
    degrees: f64,
    letters: [char; 2],
    places: usize,
    format: PositionFormat,
}

impl WrittenAngle {
    pub(crate) fn latitude(latitude: Latitude, format: PositionFormat) -> Self {
        Self {
            degrees: latitude.get(),
            letters: ['N', 'S'],
            places: 2,
            format,
        }
    }

    pub(crate) fn longitude(longitude: Longitude, format: PositionFormat) -> Self {
        Self {
            degrees: longitude.get(),
            letters: ['E', 'W'],
            places: 3,
            format,
        }
    }
}

/// The minutes have two decimals, as in a figure; that degrees have four is assumed. It is
/// rounded as a whole, so that no 60 stands anywhere. With a grid chosen it is written in
/// degrees and minutes, as it is outside the region of a grid (NSY-042).
impl fmt::Display for WrittenAngle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [plus, minus] = self.letters;
        let (letter, places) = (if self.degrees < 0.0 { minus } else { plus }, self.places);
        let in_parts = |parts: f64| (self.degrees.abs() * parts + 0.5) as u64;
        match self.format {
            PositionFormat::Degrees => {
                let parts = in_parts(10_000.0);
                let [whole, part] = [parts / 10_000, parts % 10_000];
                write!(f, "{letter}{whole:0places$}.{part:04}\u{b0}")
            }
            PositionFormat::Seconds => {
                let parts = in_parts(3_600.0);
                let [whole, minutes, seconds] = [parts / 3_600, parts / 60 % 60, parts % 60];
                write!(
                    f,
                    "{letter}{whole:0places$}\u{b0}{minutes:02}'{seconds:02}\""
                )
            }
            _ => {
                let parts = in_parts(6_000.0);
                let [whole, minutes, part] = [parts / 6_000, parts / 100 % 60, parts % 100];
                write!(f, "{letter}{whole:0places$}\u{b0}{minutes:02}.{part:02}'")
            }
        }
    }
}
