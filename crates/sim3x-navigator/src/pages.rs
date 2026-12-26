//! The pages, and the way back from each.

use crate::database::DATABASES;
use crate::fuel::FuelField;
use crate::number::NumberEntry;
use crate::scroll::Scroll;

/// How many pages the way back holds. No way down is longer.
const DEPTH: usize = 8;

/// A page, with what was done on it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Page {
    /// The first start page.
    Copyright,
    /// The start page with software and databases.
    Databases,
    /// The question which databases to take from the card.
    Updates {
        /// Those that are taken.
        chosen: [bool; DATABASES],
    },
    /// The start page with the test values for the instruments, and the fuel.
    SelfTest,
    /// A keypad for a value of the fuel.
    Fuel(FuelField, NumberEntry),
    /// The capacities behind the keys 'Full' and 'Tabs'.
    Capacities,
    /// The Home page.
    Home(Scroll),
    /// The list of messages.
    Messages(Scroll),
}

/// The page that is shown and those before it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Pages {
    pub(crate) shown: Page,
    before: [Option<Page>; DEPTH],
}

impl Pages {
    /// `page` as the first of its row.
    pub(crate) const fn first(page: Page) -> Self {
        Self {
            shown: page,
            before: [None; DEPTH],
        }
    }

    /// Opens `page` on the one that is shown.
    pub(crate) fn open(&mut self, page: Page) {
        self.before.rotate_right(1);
        let [last, ..] = &mut self.before;
        *last = Some(self.shown);
        self.shown = page;
    }

    pub(crate) const fn has_way_back(&self) -> bool {
        matches!(self.before, [Some(_), ..])
    }

    /// Goes to the page before. Whether there is one.
    pub(crate) fn back(&mut self) -> bool {
        let [last, ..] = &mut self.before;
        let Some(page) = last.take() else {
            return false;
        };
        self.before.rotate_left(1);
        self.shown = page;
        true
    }
}
