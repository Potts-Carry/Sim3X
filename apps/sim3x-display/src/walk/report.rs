//! What a walk found, and the tables it is written to.

use std::collections::BTreeMap;
use std::path::Path;

use sim_glass::{Rect, UnitFrame};
use sim3x::unit::{Word, words};

use super::error::WalkError;

/// The table of everything pressed.
pub(super) const PRESSES: &str = "presses.tsv";
/// The table of every place.
pub(super) const PLACES: &str = "places.tsv";

/// What came of pressing something.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Verdict {
    /// A part of the display could not be drawn.
    Fault,
    /// It led to another page, window or tab.
    Moved,
    /// The avionics or the display refused, and said why.
    Refused,
    /// It was not sent to the simulator.
    Held,
    /// It was sent, and the simulator did not do it in time.
    Unanswered,
    /// The picture or the avionics changed.
    Changed,
    /// It was so already.
    Already,
    /// The display remembers something new, but shows the same.
    Unseen,
    /// Nothing happened.
    Nothing,
}

impl Verdict {
    pub(super) const fn name(self) -> &'static str {
        match self {
            Self::Fault => "fault",
            Self::Moved => "moved",
            Self::Refused => "refused",
            Self::Held => "held back",
            Self::Unanswered => "unanswered",
            Self::Changed => "changed",
            Self::Already => "already so",
            Self::Unseen => "unseen",
            Self::Nothing => "nothing",
        }
    }
}

/// Something that was pressed.
#[derive(Debug, Clone)]
pub(super) struct Press {
    /// The page or window it was on.
    pub(super) place: String,
    /// How it was worked.
    pub(super) gesture: &'static str,
    /// What it is, with a number if there are several of that name in the place.
    pub(super) name: String,
    /// What is lettered on it.
    pub(super) label: String,
    pub(super) verdict: Verdict,
    /// The place after it.
    pub(super) to: String,
    /// What it asked of the avionics, and what became of that.
    pub(super) sent: Vec<String>,
    /// Why it was refused or went wrong.
    pub(super) said: String,
}

/// A page or window that was reached.
#[derive(Debug, Clone)]
pub(super) struct Place {
    pub(super) name: String,
    /// What was pressed to come here first.
    pub(super) path: Vec<String>,
    /// The values that have no data, by what is lettered beside them.
    pub(super) blanks: Vec<String>,
    /// What could not be drawn.
    pub(super) fault: String,
    /// The file with its picture.
    pub(super) picture: String,
}

/// What a walk found.
#[derive(Debug, Clone, Default)]
pub(super) struct Found {
    pub(super) places: Vec<Place>,
    pub(super) presses: Vec<Press>,
    /// It ended before everything was tried.
    pub(super) cut_short: bool,
}

/// What is lettered in `rect` of a frame with `words`.
pub(super) fn label(words: &[Word], rect: Rect) -> String {
    let on_it = words.iter().filter(|word| rect.contains(word.at));
    let on_it: Vec<&str> = on_it.map(|word| word.text.trim()).collect();
    on_it.join(" ")
}

/// The values on `frame` that have no data, by the nearest words above them or to their left.
pub(super) fn blanks(frame: &UnitFrame) -> Vec<String> {
    let words = words(frame);
    let is_blank = |word: &&Word| word.text.contains('_');
    let named = |blank: &Word| {
        let before = words.iter().filter(|word| {
            let is_word = word.text.chars().any(char::is_alphabetic) && !is_blank(word);
            is_word && word.at.y < blank.at.y + 6.0 && word.at.x < blank.at.x + 80.0
        });
        let far = |word: &&Word| (word.at.x - blank.at.x).hypot(2.0 * (word.at.y - blank.at.y));
        let nearest = before.min_by(|a, b| far(a).total_cmp(&far(b)));
        nearest.map_or_else(|| "?".to_owned(), |word| word.text.clone())
    };
    words.iter().filter(is_blank).map(named).collect()
}

/// How often each verdict was given.
pub(super) fn sums(found: &Found) -> BTreeMap<&'static str, usize> {
    let mut sums = BTreeMap::new();
    for press in &found.presses {
        let sum = sums.entry(press.verdict.name()).or_insert(0_usize);
        *sum = sum.wrapping_add(1);
    }
    sums.insert("places", found.places.len());
    sums
}

/// Writes what was `found` to two tables in the folder `out`, with tabs between the columns.
pub(super) fn write_blocking(found: &Found, out: &Path) -> Result<(), WalkError> {
    let presses = found.presses.iter().map(|press| {
        row(&[
            &press.place,
            press.gesture,
            &press.name,
            &press.label,
            press.verdict.name(),
            &press.to,
            &press.sent.join("; "),
            &press.said,
        ])
    });
    let head = row(&[
        "place", "gesture", "name", "label", "verdict", "to", "sent", "said",
    ]);
    table_blocking(&out.join(PRESSES), head, presses)?;
    let places = found.places.iter().map(|place| {
        row(&[
            &place.name,
            &place.path.join(" > "),
            &place.blanks.join("; "),
            &place.fault,
            &place.picture,
        ])
    });
    let head = row(&["place", "path", "without data", "fault", "picture"]);
    table_blocking(&out.join(PLACES), head, places)
}

fn table_blocking(
    path: &Path,
    head: String,
    rows: impl Iterator<Item = String>,
) -> Result<(), WalkError> {
    let text: String = std::iter::once(head).chain(rows).collect();
    std::fs::write(path, text).map_err(WalkError::file(path))
}

/// A line of a table: what would end a column or a line is a space in it.
fn row(columns: &[&str]) -> String {
    let clean = |column: &&str| column.replace(['\t', '\n', '\r'], " ");
    let columns: Vec<String> = columns.iter().map(clean).collect();
    columns.join("\t") + "\n"
}
