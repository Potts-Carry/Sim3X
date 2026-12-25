//! A failure as it is written on a command line: its name, and when it begins.

use alloc::borrow::ToOwned;
use alloc::string::String;
use core::fmt;
use core::str::FromStr;

use super::Failure;

/// A failure, and how long the avionics are to work before it begins.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlannedFailure {
    /// The failure.
    pub failure: Failure,
    /// Seconds until it begins.
    pub after_s: f64,
}

/// Why a written failure is none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnreadFailure {
    /// No failure has this name.
    Unknown(String),
    /// What stands behind the `@` is no number of seconds.
    Seconds(String),
}

impl fmt::Display for UnreadFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unknown(name) => write!(f, "no failure is called \"{name}\""),
            Self::Seconds(text) => write!(f, "\"{text}\" is no number of seconds"),
        }
    }
}

impl core::error::Error for UnreadFailure {}

impl FromStr for PlannedFailure {
    type Err = UnreadFailure;

    /// Reads `name` or `name@seconds`.
    fn from_str(written: &str) -> Result<Self, Self::Err> {
        let (name, seconds) = written.split_once('@').unwrap_or((written, "0"));
        let failure =
            Failure::named(name).ok_or_else(|| UnreadFailure::Unknown(name.to_owned()))?;
        let after_s: Option<f64> = seconds.parse().ok();
        let after_s = after_s
            .filter(|after_s| after_s.is_finite() && *after_s >= 0.0)
            .ok_or_else(|| UnreadFailure::Seconds(seconds.to_owned()))?;
        Ok(Self { failure, after_s })
    }
}
