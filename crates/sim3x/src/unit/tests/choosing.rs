//! Choosing from the lists and the menus the display opens.

use sim_glass::pt;

use super::crew::Crew;
use crate::unit::Key;
use crate::unit::act::{Act, Popup, Tabs};

impl Crew {
    /// Takes the option `label` of the list on top.
    pub(super) fn choose(&mut self, label: &str) {
        let Some(Popup::Choices(choices)) = self.top() else {
            panic!("no list to find {label} in: {:?}", self.top());
        };
        let mut options = choices.options.iter();
        let act = options.find(|(name, _)| name == label);
        let act = act.unwrap_or_else(|| panic!("no {label} in {choices:?}"));
        let act = act.1.clone();
        self.reach(|other| *other == act);
        self.tap(&act);
    }

    /// Pushes the list on top up with a finger, and then down, until what `wanted` accepts is
    /// in sight.
    pub(super) fn reach(&mut self, wanted: impl Fn(&Act) -> bool) {
        for step in 0..40 {
            if self.offers(&wanted) {
                return;
            }
            let list = self.unit.hits.iter().rev();
            let mut list = list.filter(|hit| matches!(hit.action, Act::Scroll(..)));
            let Some(area) = list.next().map(|hit| hit.rect) else {
                return;
            };
            let from = area.centre();
            let way = if step < 20 { 1.0 } else { -1.0 };
            let to = |by: f32| pt(from.x, from.y - way * by);
            self.finger(&[from, to(30.0), to(area.h * 0.4)]);
        }
    }

    /// Opens the list `title`, wherever its button is, and takes the option `label`.
    pub(super) fn set(&mut self, title: &str, label: &str) {
        self.reach(|act| opens_list(act, title));
        self.tap_on(|act| opens_list(act, title));
        self.choose(label);
    }

    /// Turns the open setup of the map to `tab`, drawing the tabs along with a finger until
    /// it is in sight.
    pub(super) fn turn_to_tab(&mut self, tab: usize) {
        let wanted = Act::Tab(Tabs::MapSetup, tab);
        for _ in 0..12 {
            if self.offers(|act| *act == wanted) {
                return self.tap(&wanted);
            }
            let tabs = |act: &Act| match act {
                Act::Tab(Tabs::MapSetup, index) => Some(*index),
                _ => None,
            };
            let first = self.unit.hits.iter().filter_map(|hit| tabs(&hit.action));
            let first = first.min().unwrap();
            let from = self.place(|act| tabs(act).is_some()).unwrap();
            let by = if first < tab { -60.0 } else { 60.0 };
            let along = |part: f32| pt(from.x + by * part, from.y);
            self.finger(&[along(0.0), along(1.0), along(2.0), along(3.0)]);
        }
        panic!("no tab {tab}");
    }

    /// Answers yes to what the display asks.
    pub(super) fn confirm(&mut self) {
        let Some(Popup::Confirm { act, .. }) = self.top() else {
            panic!("nothing is asked: {:?}", self.top());
        };
        let yes = Act::All(vec![Act::Close, *act.clone()]);
        self.tap(&yes);
    }

    /// Opens the menu of the window on top and touches what `wanted` accepts.
    pub(super) fn menu(&mut self, wanted: impl Fn(&Act) -> bool) {
        self.key(Key::Menu);
        assert_eq!(self.top(), Some(&Popup::WindowMenu));
        self.tap_on(wanted);
    }
}

/// `act` opens the list `title`.
pub(super) fn opens_list(act: &Act, title: &str) -> bool {
    match act {
        Act::Open(Popup::Choices(choices)) | Act::Instead(Popup::Choices(choices)) => {
            choices.title == title
        }
        _ => false,
    }
}

/// `act` asks a question that begins so.
pub(super) fn asks(act: &Act, question: &str) -> bool {
    matches!(act, Act::Instead(Popup::Confirm { question: asked, .. }) | Act::Open(Popup::Confirm { question: asked, .. })
        if asked.starts_with(question))
}
