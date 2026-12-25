//! What a pilot does with the checklists.

use alloc::boxed::Box;

use serde::{Deserialize, Serialize};

use crate::checklists::{CardLists, ListAt};

/// Works the checklists.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CheckCommand {
    /// Turns to a list.
    Turn(ListAt),
    /// Ticks the item of a list, or clears it.
    Item(ListAt, usize, bool),
    /// Clears a list.
    Clear(ListAt),
    /// Clears every list.
    ClearAll,
    /// The host: the file of checklists on the card, or none.
    Card(Option<Box<CardLists>>),
}
