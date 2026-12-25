//! The names airports have under their identifiers where a map is close enough.

use std::collections::BTreeMap;

use sim_glass::{MapProjection, Point, Rect, pt};

use super::super::super::View;
use super::super::super::detail::Shows;

/// Letters a line of a name has at most, unless a single word has more.
const LETTERS: usize = 11;
/// Lines of a name at most.
const LINES: usize = 3;
/// How much smaller a name is than the identifier above it.
const SMALLER: f32 = 0.9;
/// The mean width of a letter, as a part of its size.
const LETTER_WIDE: f32 = 0.56;

/// How a name stands over its airport.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Name {
    pub(crate) lines: Vec<String>,
    /// Size of its letters, pixels.
    pub(crate) size: f32,
}

impl Name {
    /// The name `text` under an identifier with letters of `size`.
    fn under(text: &str, size: f32) -> Self {
        let mut lines: Vec<String> = Vec::new();
        for word in text.split_whitespace() {
            let full = lines.len() == LINES;
            match lines.last_mut() {
                Some(line) if line.len() + 1 + word.len() <= LETTERS => {
                    line.push(' ');
                    line.push_str(word);
                }
                _ if full => break,
                _ => lines.push(word.to_owned()),
            }
        }
        let size = size * SMALLER;
        Self { lines, size }
    }

    /// The height of a line, pixels.
    pub(crate) fn line_high(&self) -> f32 {
        self.size + 1.5
    }

    /// The height of the whole, by which the identifier stands higher.
    pub(crate) fn high(&self) -> f32 {
        self.lines.len() as f32 * self.line_high()
    }

    /// What it covers together with its identifier, over a symbol at `at` of so many pixels
    /// from its middle to its edge.
    fn plate(&self, at: Point, half: f32, ident_size: f32) -> Rect {
        let letters = self.lines.iter().map(String::len).max().unwrap_or(0);
        let wide = letters as f32 * LETTER_WIDE * self.size + 5.0;
        let high = self.high() + ident_size + 4.0;
        let foot = at.y - half - 2.0;
        Rect::centred(pt(at.x, foot - high / 2.0), wide.max(34.0), high)
    }
}

/// The names there is a place for among what is `taken`, by the identifiers of their
/// airports. Each takes its place from those after it.
pub(super) fn placed(
    view: &View<'_>,
    map: &MapProjection,
    taken: &mut Vec<Rect>,
) -> BTreeMap<String, Name> {
    let shows = Shows::on(view, map);
    let mut names = BTreeMap::new();
    if !shows.airport_names() {
        return names;
    }
    for mark in &view.cache.around.marks {
        let point = &mark.point;
        let at = map.project(point.at.lat_deg, point.at.lon_deg);
        let size = super::points::ident_size(&shows, point.kind);
        let name = Name::under(&point.name, size);
        let plate = name.plate(at, super::points::AIRPORT_PX, size);
        let own = |other: &Rect| other.contains(at);
        let free = taken
            .iter()
            .all(|other| own(other) || !super::room::overlap(other, &plate));
        if free && !name.lines.is_empty() && map.rect.contains(at) {
            taken.push(plate);
            names.insert(point.ident.clone(), name);
        }
    }
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_broken_between_its_words() {
        let lines = |text| Name::under(text, 10.0).lines;
        assert_eq!(lines("VINLAND VALLEY"), ["VINLAND", "VALLEY"]);
        assert_eq!(lines("JOHNSON CO EXECUTIVE"), ["JOHNSON CO", "EXECUTIVE"]);
        assert_eq!(lines("NEW CENTURY AIRCENTER"), ["NEW CENTURY", "AIRCENTER"]);
        assert_eq!(lines("A B C D E F G H"), ["A B C D E F", "G H"]);
        let long = lines("GEORGE WASHINGTON CARVER MEMORIAL REGIONAL");
        assert_eq!(long, ["GEORGE", "WASHINGTON", "CARVER"]);
        assert!(lines("").is_empty());
    }
}
