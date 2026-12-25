//! Checklists, and reading them from a text.
//!
//! The README of this crate describes the text for those who write one. A text with a mistake
//! is refused as a whole, with the line the mistake is in: a list that lacks an item without
//! saying so is worse than none.

#[cfg(test)]
mod tests;

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

/// The longest text, bytes.
pub const LONGEST: usize = 64 << 10;
/// The most lists in a text, and the most items in a list.
const MOST: usize = 100;
/// The longest names of a group and of a list, and the longest challenge and response: what
/// fits beside each other on the display. A note runs over several lines. In characters.
const GROUP: usize = 16;
const TITLE: usize = 40;
const CHALLENGE: usize = 56;
const RESPONSE: usize = 40;
const NOTE: usize = 400;

/// A line of a checklist.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CheckItem {
    /// Something to check, and what it should be.
    Check {
        /// What to check.
        challenge: String,
        /// What it should be.
        response: String,
    },
    /// Something to know.
    Note(String),
    /// Something that must not be missed.
    Warning(String),
}

/// A checklist.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Checklist {
    /// The group it belongs to.
    pub group: String,
    /// Its title.
    pub title: String,
    /// Its lines.
    pub items: Vec<CheckItem>,
}

/// What is wrong with a line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChecklistFlaw {
    /// It has letters that are none.
    NotText,
    /// It begins with none of the marks.
    UnknownMark,
    /// There is nothing after its mark.
    NoWords,
    /// It is a list, and no group was begun.
    NoGroup,
    /// It is an item, and no list was begun.
    NoList,
    /// It is an item without a response.
    NoResponse,
    /// It is a heading with nothing beneath it.
    Empty,
    /// Its words do not fit on the display.
    LongWords,
    /// It is one more than there can be, or the text is too long.
    TooMany,
    /// The text ends, and there was no list.
    NoLists,
}

impl ChecklistFlaw {
    /// What the crew is told.
    #[must_use]
    pub const fn message(self) -> &'static str {
        match self {
            Self::NotText => "not a text",
            Self::UnknownMark => "unknown mark",
            Self::NoWords => "no words after the mark",
            Self::NoGroup => "a list without a group",
            Self::NoList => "an item without a list",
            Self::NoResponse => "no response",
            Self::Empty => "nothing beneath the heading",
            Self::LongWords => "too many letters",
            Self::TooMany => "too many lists or items",
            Self::NoLists => "no checklist",
        }
    }
}

/// Why a text was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChecklistFault {
    /// The line, the first being 1.
    pub line: u32,
    /// What is wrong with it.
    pub flaw: ChecklistFlaw,
}

impl ChecklistFault {
    /// What the crew is told.
    #[must_use]
    pub fn message(self) -> String {
        format!(
            "Checklist file, line {}: {}",
            self.line,
            self.flaw.message()
        )
    }
}

/// The checklists of a `text`.
///
/// # Errors
///
/// The first line with a mistake.
pub fn read(text: &str) -> Result<Vec<Checklist>, ChecklistFault> {
    let mut reader = Reader::default();
    // Some editors begin a text with a mark of their own.
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    for line in text.lines() {
        reader.line = reader.line.wrapping_add(1);
        reader.take(line.trim())?;
    }
    reader.finish(text)
}

/// The text as far as it is read.
#[derive(Debug, Default)]
struct Reader {
    line: u32,
    group: Option<String>,
    /// The line of the last heading, while nothing stands beneath it.
    bare: Option<u32>,
    lists: Vec<Checklist>,
    /// The last list of `lists` belongs to the present group.
    open: bool,
}

impl Reader {
    const fn fault(&self, flaw: ChecklistFlaw) -> ChecklistFault {
        ChecklistFault {
            line: self.line,
            flaw,
        }
    }

    fn take(&mut self, line: &str) -> Result<(), ChecklistFault> {
        if line.is_empty() || line.starts_with("//") {
            return Ok(());
        }
        if line.contains(|ch: char| ch == '\u{fffd}' || (ch.is_control() && ch != '\t')) {
            return Err(self.fault(ChecklistFlaw::NotText));
        }
        if let Some(title) = line.strip_prefix("##") {
            self.list(title)
        } else if let Some(group) = line.strip_prefix('#') {
            self.group(group)
        } else if let Some(check) = line.strip_prefix('-') {
            let item = self.check(check)?;
            self.item(item)
        } else if let Some(note) = line.strip_prefix('>') {
            let item = CheckItem::Note(self.words(note, NOTE)?);
            self.item(item)
        } else if let Some(warning) = line.strip_prefix('!') {
            let item = CheckItem::Warning(self.words(warning, NOTE)?);
            self.item(item)
        } else {
            Err(self.fault(ChecklistFlaw::UnknownMark))
        }
    }

    /// The words after a mark, no longer than `most`.
    fn words(&self, words: &str, most: usize) -> Result<String, ChecklistFault> {
        let words = words.trim();
        if words.is_empty() {
            Err(self.fault(ChecklistFlaw::NoWords))
        } else if words.chars().count() > most {
            Err(self.fault(ChecklistFlaw::LongWords))
        } else {
            Ok(words.to_owned())
        }
    }

    /// Begins with a heading what the lines that follow belong to.
    fn heading(&mut self) -> Result<(), ChecklistFault> {
        let bare = self.bare.replace(self.line);
        match bare {
            Some(line) => Err(ChecklistFault {
                line,
                flaw: ChecklistFlaw::Empty,
            }),
            None => Ok(()),
        }
    }

    fn group(&mut self, name: &str) -> Result<(), ChecklistFault> {
        self.group = Some(self.words(name, GROUP)?);
        self.open = false;
        self.heading()
    }

    fn list(&mut self, title: &str) -> Result<(), ChecklistFault> {
        if title.starts_with('#') {
            return Err(self.fault(ChecklistFlaw::UnknownMark));
        }
        let title = self.words(title, TITLE)?;
        let group = self.group.clone();
        let group = group.ok_or(self.fault(ChecklistFlaw::NoGroup))?;
        if self.lists.len() >= MOST {
            return Err(self.fault(ChecklistFlaw::TooMany));
        }
        if !self.open {
            // The group has a list now.
            self.bare = None;
        }
        self.heading()?;
        self.open = true;
        self.lists.push(Checklist {
            group,
            title,
            items: Vec::new(),
        });
        Ok(())
    }

    fn check(&self, words: &str) -> Result<CheckItem, ChecklistFault> {
        let words = words.trim();
        if words.is_empty() {
            return Err(self.fault(ChecklistFlaw::NoWords));
        }
        // A challenge may have a colon too, as in a time of day.
        let (challenge, response) = words
            .rsplit_once(": ")
            .ok_or(self.fault(ChecklistFlaw::NoResponse))?;
        Ok(CheckItem::Check {
            challenge: self.words(challenge, CHALLENGE)?,
            response: self.words(response, RESPONSE)?,
        })
    }

    fn item(&mut self, item: CheckItem) -> Result<(), ChecklistFault> {
        let refused = self.fault(ChecklistFlaw::NoList);
        let too_many = self.fault(ChecklistFlaw::TooMany);
        let open = self.lists.last_mut().filter(|_| self.open);
        let list = open.ok_or(refused)?;
        if list.items.len() >= MOST {
            return Err(too_many);
        }
        list.items.push(item);
        self.bare = None;
        Ok(())
    }

    fn finish(mut self, text: &str) -> Result<Vec<Checklist>, ChecklistFault> {
        self.heading()?;
        self.line = self.line.max(1);
        if self.lists.is_empty() {
            Err(self.fault(ChecklistFlaw::NoLists))
        } else if text.len() > LONGEST {
            Err(self.fault(ChecklistFlaw::TooMany))
        } else {
            Ok(self.lists)
        }
    }
}
