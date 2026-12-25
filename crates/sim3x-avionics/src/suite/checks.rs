//! The checklists the crew works through: those of a file on the memory card, or else those of
//! the aircraft.

#[cfg(test)]
mod tests;

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use super::Suite;
use crate::checklists::{self, CheckItem, Checklist, ChecklistFault};
use crate::command::CheckCommand;
use crate::refusal::Refusal;

/// The file on the card.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct CardLists {
    /// A number that tells its text from another.
    mark: u64,
    lists: Vec<Checklist>,
    /// Why there are none.
    fault: Option<ChecklistFault>,
}

/// What is ticked, and the lists of the card.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Checks {
    file: Option<CardLists>,
    /// The ticked items of each list.
    ticked: Vec<Vec<bool>>,
}

impl Checks {
    pub(super) fn new(lists: &[Checklist]) -> Self {
        Self {
            file: None,
            ticked: unticked(lists),
        }
    }

    /// Whether the file on the card is known to have this `text`, or to be missing.
    #[must_use]
    pub fn knows(&self, text: Option<&str>) -> bool {
        self.file.as_ref().map(|file| file.mark) == text.map(mark)
    }

    /// Why the file on the card is not used.
    #[must_use]
    pub fn fault(&self) -> Option<ChecklistFault> {
        self.file.as_ref()?.fault
    }

    /// Whether an item is ticked.
    #[must_use]
    pub fn is_ticked(&self, list: usize, item: usize) -> bool {
        let ticks = self.ticked.get(list).and_then(|list| list.get(item));
        ticks.copied().unwrap_or(false)
    }

    /// How many items of a list are ticked.
    #[must_use]
    pub fn done(&self, list: usize) -> usize {
        let ticks = self.ticked.get(list).into_iter().flatten();
        ticks.filter(|ticked| **ticked).count()
    }
}

fn unticked(lists: &[Checklist]) -> Vec<Vec<bool>> {
    let items = lists.iter().map(|list| list.items.len());
    items.map(|items| vec![false; items]).collect()
}

/// FNV-1a.
fn mark(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |mark, byte| {
        (mark ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

impl Suite {
    /// The checklists: those of the card, else those of the aircraft.
    #[must_use]
    pub fn checklists(&self) -> &[Checklist] {
        let card = self.checks.file.as_ref();
        let card = card.filter(|file| file.fault.is_none());
        card.map_or(&self.aircraft.checklists, |file| &file.lists)
    }

    pub(super) fn check(&mut self, check: CheckCommand) -> Result<(), Refusal> {
        match check {
            CheckCommand::Item(list, item, done) => {
                let of = self.checklists().get(list);
                let of = of.and_then(|list| list.items.get(item));
                let is_check = matches!(of, Some(CheckItem::Check { .. }));
                let ticks = self.checks.ticked.get_mut(list).filter(|_| is_check);
                let tick = ticks.and_then(|list| list.get_mut(item));
                *tick.ok_or(Refusal::NoSuchItem)? = done;
            }
            CheckCommand::ResetList(list) => {
                let list = self.checks.ticked.get_mut(list);
                list.ok_or(Refusal::NoSuchItem)?.fill(false);
            }
            CheckCommand::ResetAll => {
                for list in &mut self.checks.ticked {
                    list.fill(false);
                }
            }
            CheckCommand::Card(text) => self.take_file(text),
        }
        Ok(())
    }

    /// Takes the text of the file on the card, or that there is none.
    fn take_file(&mut self, text: Option<String>) {
        if self.checks.knows(text.as_deref()) {
            return;
        }
        self.checks.file = text.map(|text| {
            let read = checklists::read(&text);
            CardLists {
                mark: mark(&text),
                fault: read.as_ref().err().copied(),
                lists: read.unwrap_or_default(),
            }
        });
        self.checks.ticked = unticked(self.checklists());
        if let Some(fault) = self.checks.fault() {
            self.alerts.tell(fault.message(), self.sensed.uptime_s);
        }
    }
}
