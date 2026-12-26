//! What stands round a page.

use crate::fuel::FuelField;
use crate::home::{COLUMNS, HomeKey, ROWS_IN_VIEW};
use crate::navigator::Navigator;
use crate::pages::Page;
use crate::scroll::ScrollKeys;
use crate::system::{SystemKey, SystemPage};
use crate::view::{CHOICES_IN_VIEW, MESSAGES_IN_VIEW};

/// The colour something stands in, by what it means.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Ink {
    /// Names, and keys that do something (NUN-007).
    White,
    /// A value that can be changed (NUN-007).
    Cyan,
    /// What is in use.
    Green,
    /// What needs attention, such as a database that is out of date (NPW-010).
    Amber,
    /// What does nothing now.
    Grey,
}

/// The column at the left, from the top (NUN-004).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Left {
    /// The key of this page.
    pub key: Option<LeftKey>,
    /// 'MSG'.
    pub messages: Option<MessageKey>,
    /// The key at the bottom.
    pub back: Option<BackKey>,
}

/// A key at the left that belongs to the page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LeftKey {
    /// Opens the capacities behind 'Full' and 'Tabs' (NPW-024).
    SetCapacities,
    /// Leads to the providers of corrections (NGP-013).
    Providers,
}

impl LeftKey {
    /// Its words.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SetCapacities => "Set Full/Tabs",
            Self::Providers => "SBAS",
        }
    }
}

/// The key 'MSG'.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MessageKey {
    /// A message waits that nobody has read (NMS-001).
    pub blinks: bool,
}

impl MessageKey {
    /// Its word.
    pub const WORD: &str = "MSG";
}

/// The key that leads to the page before.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BackKey {
    /// Nothing was entered on this page.
    Back,
    /// Something was, and is thrown away (NUN-005).
    Cancel,
}

impl BackKey {
    /// Its word.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Back => "Back",
            Self::Cancel => "Cancel",
        }
    }
}

/// What stands at the bottom of the right side.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Right {
    /// Nothing.
    Empty,
    /// 'Continue'.
    Continue,
    /// 'Enter'.
    Enter,
    /// 'Update', and whether anything is chosen for it.
    Update(bool),
    /// 'Up' and 'Down'.
    Scroll(ScrollKeys),
}

impl Navigator {
    pub(super) fn left(&self) -> Left {
        let page = self.shown();
        let is_changed =
            matches!(page, Page::Fuel(_, entry) | Page::Amount(_, entry, _) if entry.is_changed());
        Left {
            key: match page {
                Page::Fuel(FuelField::OnBoard, _) => Some(LeftKey::SetCapacities),
                Page::Settings(SystemPage::Main(SystemKey::GpsStatus)) => Some(LeftKey::Providers),
                _ => None,
            },
            messages: self.session.is_started.then(|| MessageKey {
                blinks: self.has_unread_message(),
            }),
            back: self.session.pages.has_way_back().then_some(if is_changed {
                BackKey::Cancel
            } else {
                BackKey::Back
            }),
        }
    }

    pub(super) fn right(&self) -> Right {
        match self.shown() {
            Page::Copyright | Page::Capacities | Page::Settings(_) => Right::Empty,
            Page::Databases | Page::SelfTest => Right::Continue,
            Page::Updates { chosen } => {
                let offered = self.updates();
                let mut pairs = offered.iter().zip(chosen);
                Right::Update(pairs.any(|(update, is_chosen)| is_chosen && update.is_some()))
            }
            Page::Fuel(..) | Page::Amount(..) => Right::Enter,
            Page::Home(scroll) => {
                Right::Scroll(scroll.keys(HomeKey::ALL.len() / COLUMNS, ROWS_IN_VIEW))
            }
            Page::System(scroll) => {
                let rows = SystemKey::ALL.len().div_ceil(COLUMNS);
                Right::Scroll(scroll.keys(rows, ROWS_IN_VIEW))
            }
            Page::Choice(setting, scroll) => {
                Right::Scroll(scroll.keys(setting.words().len(), CHOICES_IN_VIEW))
            }
            Page::Messages(scroll) => {
                Right::Scroll(scroll.keys(self.session.messages.count(), MESSAGES_IN_VIEW))
            }
        }
    }
}
