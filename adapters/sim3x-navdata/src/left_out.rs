//! What the avionics have no room for: it is counted and named, never lost in silence.
//!
//! Only a radio site can have an identifier that is too long. Those of airports, navaids, fixes
//! and airways, and those in the records of legs, stand in columns of eight letters at most.

use sim3x_avionics::navdata::{Ident, PlaceName, place_name};

/// What had no room when a database was opened.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct LeftOut {
    /// The identifiers of the points that are not in it.
    pub(crate) points: Vec<String>,
    /// The whole names of those that have a shorter one in it.
    pub(crate) names: Vec<String>,
}

impl LeftOut {
    /// `ident` as an identifier. None, and one point more, where it is too long.
    pub(crate) fn ident(&mut self, ident: &str) -> Option<Ident> {
        let kept = Ident::new(ident).ok();
        if kept.is_none() {
            self.points.push(ident.to_owned());
        }
        kept
    }

    /// `name` as the name of a point, cut where it is too long.
    pub(crate) fn name(&mut self, name: &str) -> PlaceName {
        let kept = place_name(name);
        if kept.len() < name.len() {
            self.names.push(name.to_owned());
        }
        kept
    }

    /// Tells the log how many there are, and which.
    pub(crate) fn log(&self) {
        let Self { points, names } = self;
        if !points.is_empty() {
            let count = points.len();
            tracing::warn!(
                count,
                ?points,
                "points left out, their identifiers are too long"
            );
        }
        if !names.is_empty() {
            let count = names.len();
            tracing::warn!(count, ?names, "names of points are too long and were cut");
        }
    }
}
