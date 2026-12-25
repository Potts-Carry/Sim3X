//! The broadcasts of airports, word by word as a radio receives them.
//!
//! Only their words are given: the voice belongs to whatever makes the sound.

#[cfg(test)]
mod tests;

use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

use super::Metar;
use crate::earth::{wrap_180, wrap_360};
use crate::navdata::{Airport, RunwayEnd};

/// A word of a broadcast.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Word {
    /// A figure, zero to nine.
    Digit(u8),
    /// A letter from A to Z, by its name on the radio.
    Letter(char),
    /// Any other.
    Saying(Saying),
    /// The end of a sentence.
    Pause,
}

/// What is said beside figures and letters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Saying {
    /// "Airport".
    Airport,
    /// "Information".
    Information,
    /// "Automated weather observation".
    AutomatedObservation,
    /// "Wind".
    Wind,
    /// "Variable".
    Variable,
    /// "At".
    At,
    /// "Gusting".
    Gusting,
    /// "Calm".
    Calm,
    /// "Visibility".
    Visibility,
    /// "Less than".
    LessThan,
    /// "One half".
    OneHalf,
    /// "One quarter".
    OneQuarter,
    /// "Three quarters".
    ThreeQuarters,
    /// "Rain".
    Rain,
    /// "Snow".
    Snow,
    /// A few clouds at a height.
    Few,
    /// Scattered clouds at a height.
    Scattered,
    /// "Ceiling".
    Ceiling,
    /// "Sky clear".
    SkyClear,
    /// "Hundred".
    Hundred,
    /// "Thousand".
    Thousand,
    /// "Temperature".
    Temperature,
    /// "Dew point".
    DewPoint,
    /// "Minus".
    Minus,
    /// "Altimeter".
    Altimeter,
    /// "Landing and departing runway".
    RunwayInUse,
    /// "Left".
    Left,
    /// "Center".
    Center,
    /// "Right".
    Right,
    /// "Advise on initial contact you have information".
    AdviseYouHave,
}

/// What one communication radio receives of the broadcasts of airports. Nothing when it
/// receives none, or somebody whose words are not known here.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Broadcasts {
    /// On the active frequency.
    pub active: Vec<Word>,
    /// On the standby frequency, which a radio can listen to as well.
    pub standby: Vec<Word>,
}

/// A report as an airport reads it out.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bulletin<'a> {
    /// The weather.
    pub report: &'a Metar,
    /// When it was observed, minutes after midnight.
    pub utc_min: u32,
    /// The variation there, degrees east: a spoken wind is magnetic.
    pub variation_deg: f64,
    /// What a tower adds.
    pub tower: Option<Terminal<'a>>,
}

/// What the broadcast of an airport with a tower has besides the weather.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Terminal<'a> {
    /// The letter of this information.
    pub letter: char,
    /// The runway in use, such as `24L`.
    pub runway: &'a str,
}

/// Minutes before every hour at which a tower observes the weather it then reads out.
const BEFORE_THE_HOUR_MIN: i64 = 7;

impl<'a> Terminal<'a> {
    /// What a tower adds to weather `observed_min` minutes after some midnight, with the
    /// wind from `wind_deg` true: the letters follow each other from hour to hour, and the
    /// runway in use is the end of the longest that faces the wind.
    #[must_use]
    pub fn of(airport: &'a Airport, observed_min: i64, wind_deg: Option<f64>) -> Self {
        let hour = (observed_min + BEFORE_THE_HOUR_MIN).div_euclid(60);
        let letter = hour.rem_euclid(26) as u8;
        let mut runways = airport.runways.iter();
        let first = runways.next();
        let longest = runways.fold(first, |longest, runway| {
            longest
                .filter(|longest| longest.length_ft >= runway.length_ft)
                .or(Some(runway))
        });
        let ends = longest.map(|runway| &runway.ends);
        let facing = ends.map(|[one, other]| {
            let off = |end: &RunwayEnd| {
                wind_deg.map_or(0.0, |wind| libm::fabs(wrap_180(wind - end.course_deg)))
            };
            if off(other) < off(one) { other } else { one }
        });
        Self {
            letter: char::from(b'A' + letter),
            runway: facing.map_or("", |end| end.ident.as_str()),
        }
    }

    /// The minute of the last observation that a tower reads out at the minute `now`.
    #[must_use]
    pub const fn observed(now: i64) -> i64 {
        (now + BEFORE_THE_HOUR_MIN).div_euclid(60) * 60 - BEFORE_THE_HOUR_MIN
    }
}

/// Collects the words.
#[derive(Default)]
struct Speech(Vec<Word>);

impl Speech {
    fn say(&mut self, saying: Saying) {
        self.0.push(Word::Saying(saying));
    }

    /// The last `places` figures of `number`, one after another.
    fn digits(&mut self, number: u32, places: u32) {
        for place in (0..places).rev() {
            let digit = number / 10_u32.pow(place) % 10;
            self.0.push(Word::Digit(digit as u8));
        }
    }

    /// `number` without zeros in front of it.
    fn number(&mut self, number: u32) {
        let places = number.checked_ilog10().unwrap_or(0) + 1;
        self.digits(number, places);
    }

    fn spelled(&mut self, name: &str) {
        self.0.extend(name.chars().filter_map(|letter| {
            letter
                .to_digit(10)
                .map(|digit| Word::Digit(digit as u8))
                .or_else(|| letter.is_ascii_uppercase().then_some(Word::Letter(letter)))
        }));
    }

    fn pause(&mut self) {
        self.0.push(Word::Pause);
    }

    fn wind(&mut self, report: &Metar, variation_deg: f64) {
        self.say(Saying::Wind);
        let knots = libm::round(report.wind_kt.max(0.0)) as u32;
        match report.wind_deg {
            _ if knots == 0 => self.say(Saying::Calm),
            None if knots < CALM_KT => self.say(Saying::Calm),
            None => self.say(Saying::Variable),
            Some(from) => {
                let tens = libm::round(wrap_360(from - variation_deg) / 10.0) as u32;
                // North is three six zero.
                let tens = if tens == 0 { 36 } else { tens };
                self.digits(tens * 10, 3);
            }
        }
        if knots >= CALM_KT || (knots > 0 && report.wind_deg.is_some()) {
            self.say(Saying::At);
            self.number(knots);
        }
        if let Some(gust) = report.gust_kt {
            self.say(Saying::Gusting);
            self.number(libm::round(gust) as u32);
        }
        self.pause();
    }

    fn visibility(&mut self, miles: f64) {
        self.say(Saying::Visibility);
        let quarters = libm::floor(miles.max(0.0) * 4.0) as u32;
        let (whole, part) = (quarters / 4, quarters % 4);
        match (whole, part) {
            (0, 0) => {
                self.say(Saying::LessThan);
                self.say(Saying::OneQuarter);
            }
            (1.., _) => self.number(whole),
            (0, _) => {}
        }
        // Fractions are told only of a short visibility.
        match part {
            1 if whole < 3 => self.say(Saying::OneQuarter),
            2 if whole < 3 => self.say(Saying::OneHalf),
            3 if whole < 3 => self.say(Saying::ThreeQuarters),
            _ => {}
        }
        self.pause();
    }

    /// A height in hundreds of feet, as "three thousand five hundred".
    fn hundreds(&mut self, feet: f64) {
        let hundreds = libm::round(feet.max(0.0) / 100.0) as u32;
        if hundreds >= 10 {
            self.number(hundreds / 10);
            self.say(Saying::Thousand);
        }
        if !hundreds.is_multiple_of(10) {
            self.digits(hundreds, 1);
            self.say(Saying::Hundred);
        }
    }

    fn degrees(&mut self, what: Saying, celsius: Option<f64>) {
        let Some(celsius) = celsius else { return };
        self.say(what);
        let whole = libm::round(celsius);
        if whole < 0.0 {
            self.say(Saying::Minus);
        }
        self.number(libm::fabs(whole) as u32);
    }
}

/// A wind of less than this has no direction, knots.
const CALM_KT: u32 = 3;

impl Bulletin<'_> {
    /// What is read out.
    #[must_use]
    pub fn words(&self) -> Vec<Word> {
        let report = self.report;
        let mut speech = Speech::default();
        speech.spelled(&report.ident);
        speech.say(Saying::Airport);
        match &self.tower {
            Some(tower) => {
                speech.say(Saying::Information);
                speech.0.push(Word::Letter(tower.letter));
            }
            None => speech.say(Saying::AutomatedObservation),
        }
        speech.pause();
        let clock = self.utc_min / 60 % 24 * 100 + self.utc_min % 60;
        speech.digits(clock, 4);
        speech.0.push(Word::Letter('Z'));
        speech.pause();
        speech.wind(report, self.variation_deg);
        if let Some(miles) = report.visibility_sm {
            speech.visibility(miles);
        }
        if let Some(falling) = falling(&report.text) {
            speech.say(falling);
            speech.pause();
        }
        let mut clouds = false;
        for (cover, feet) in thin(&report.text) {
            clouds = true;
            speech.say(cover);
            speech.hundreds(feet);
            speech.pause();
        }
        if let Some(feet) = report.ceiling_ft {
            speech.say(Saying::Ceiling);
            speech.hundreds(feet);
            speech.pause();
        } else if !clouds {
            speech.say(Saying::SkyClear);
            speech.pause();
        }
        speech.degrees(Saying::Temperature, report.temperature_c);
        speech.degrees(Saying::DewPoint, report.dewpoint_c);
        speech.pause();
        if let Some(inches) = report.altimeter_inhg {
            speech.say(Saying::Altimeter);
            speech.digits(libm::round(inches.max(0.0) * 100.0) as u32, 4);
            speech.pause();
        }
        if let Some(tower) = &self.tower {
            speech.runway(tower.runway);
            speech.say(Saying::AdviseYouHave);
            speech.0.push(Word::Letter(tower.letter));
            speech.pause();
        }
        speech.0
    }
}

impl Speech {
    fn runway(&mut self, runway: &str) {
        let side = match runway.chars().last() {
            Some('L') => Some(Saying::Left),
            Some('C') => Some(Saying::Center),
            Some('R') => Some(Saying::Right),
            _ => None,
        };
        let number = runway.trim_end_matches(|letter: char| !letter.is_ascii_digit());
        if number.is_empty() {
            return;
        }
        self.say(Saying::RunwayInUse);
        self.spelled(number);
        if let Some(side) = side {
            self.say(side);
        }
        self.pause();
    }
}

/// The layers of cloud in the code of a report that are no ceiling, with their heights, feet.
fn thin(text: &str) -> impl Iterator<Item = (Saying, f64)> {
    text.split_whitespace().filter_map(|group| {
        let few = group
            .strip_prefix("FEW")
            .map(|height| (Saying::Few, height));
        let scattered = || {
            group
                .strip_prefix("SCT")
                .map(|height| (Saying::Scattered, height))
        };
        let (cover, height) = few.or_else(scattered)?;
        let hundreds: u16 = height.parse().ok()?;
        Some((cover, f64::from(hundreds) * 100.0))
    })
}

/// What falls from the sky by the code of a report.
fn falling(text: &str) -> Option<Saying> {
    text.split_whitespace()
        .find_map(|group| match group.trim_start_matches(['-', '+']) {
            "RA" | "SHRA" | "TSRA" | "DZ" => Some(Saying::Rain),
            "SN" | "SHSN" | "TSSN" => Some(Saying::Snow),
            _ => None,
        })
}
