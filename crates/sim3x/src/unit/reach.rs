//! What can be pressed on the screen, for a program that goes through the pages and windows
//! by itself.
//!
//! Everything has a name that is the same in every flight and with every host: a value, an
//! identifier or a place in it is left out. So two walks can be compared.

mod names;
mod words;

use std::hash::{DefaultHasher, Hash, Hasher};

use sim_glass::{HitRegion, MapProjection, Point, Rect, TouchTracker, pt};
use sim3x_avionics::Command;

use super::DisplayUnit;
use super::act::{Act, Dragging};
use super::painter::SCREEN;
use super::state::{ChartAct, State};

pub use words::{Word, words};

/// Parts of the width and the height of a region at which a finger may reach it, in tenths, the
/// middle first.
const PLACES: [u8; 7] = [5, 2, 8, 1, 9, 3, 7];

/// How something on the screen is worked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reach {
    /// It is touched.
    Touch,
    /// It goes to where the finger is.
    Slide,
    /// It is dragged.
    Drag {
        /// From side to side, not up and down.
        level: bool,
        /// How far it goes, pixels.
        limit_px: u32,
    },
}

/// Something on the screen that a finger can work.
#[derive(Debug, Clone, PartialEq)]
pub struct Touchable {
    /// What it does.
    pub name: String,
    /// Another number for each thing that does something else, values and all.
    pub id: u64,
    /// The part of the screen it has.
    pub rect: Rect,
    /// Where a finger reaches it: nothing lies over it there.
    pub at: Point,
    /// How it is worked.
    pub reach: Reach,
    /// It is part of the page, or of the window on top, and not of what stands around them.
    pub own: bool,
    /// It chooses what is chosen already.
    pub chosen: bool,
}

/// What a display shows and has open, to go back to.
#[derive(Debug, Clone)]
pub struct Moment {
    state: State,
    hits: Vec<HitRegion<Act>>,
    top_from: usize,
    projection: Option<MapProjection>,
    blind: bool,
}

impl DisplayUnit {
    /// The name of what is shown: the page or the window on top, with the tabs it is turned to.
    #[must_use]
    pub fn place(&self) -> String {
        let mut place = names::place(&self.state);
        let own = self.hits.iter().skip(self.top_from);
        let mut told = Vec::new();
        for tabs in own.filter_map(|hit| match hit.action {
            Act::Tab(tabs, _) => Some(tabs),
            _ => None,
        }) {
            if !told.contains(&tabs) {
                told.push(tabs);
                let turned = self.state.tab(tabs);
                place.push_str(&format!(
                    " [{} {turned}]",
                    names::brief(&format!("{tabs:?}"))
                ));
            }
        }
        place
    }

    /// Everything a finger can work on the screen as it was last drawn, the lowest first.
    #[must_use]
    pub fn touchables(&self) -> Vec<Touchable> {
        let hits = self.hits.iter().enumerate();
        let found = hits.filter(|(_, hit)| hit.action != Act::Nothing);
        found
            .filter_map(|(index, hit)| {
                let mut id = DefaultHasher::new();
                format!("{:?}", hit.action).hash(&mut id);
                Some(Touchable {
                    name: names::act(&hit.action),
                    id: id.finish(),
                    rect: hit.rect,
                    at: self.uncovered(index, hit)?,
                    reach: reach(&hit.action),
                    own: index >= self.top_from,
                    chosen: self.is_chosen(&hit.action),
                })
            })
            .collect()
    }

    /// Where a finger reaches the region `hit`, the one at `index`, if it can anywhere.
    fn uncovered(&self, index: usize, hit: &HitRegion<Act>) -> Option<Point> {
        // What lies over a list is on it: a finger that is dragged from there moves the list.
        let is_dragged = matches!(hit.action, Act::Scroll(..));
        let above = |at: Point| {
            let mut later = self.hits.iter().skip(index.wrapping_add(1));
            let stops = |act: &Act| !is_dragged || *act == Act::Nothing;
            later.any(|other| stops(&other.action) && other.rect.contains(at))
        };
        let share = |tenths: u8| f32::from(tenths) / 10.0;
        let mut places = PLACES
            .iter()
            .flat_map(|y| PLACES.iter().map(move |x| (share(*x), share(*y))));
        places.find_map(|(x, y)| {
            let at = pt(hit.rect.x + hit.rect.w * x, hit.rect.y + hit.rect.h * y);
            (SCREEN.contains(at) && !above(at)).then_some(at)
        })
    }

    fn is_chosen(&self, act: &Act) -> bool {
        let state = &self.state;
        match act {
            Act::Tab(tabs, index) => state.tab(*tabs) == *index,
            Act::Show(page) => state.split && state.page == *page,
            Act::Landmark(kind) => state.landmark == *kind,
            Act::Chart(ChartAct::Choose(index)) => state.chart.chosen == *index,
            _ => false,
        }
    }

    /// What it shows and has open now, with no finger on it.
    #[must_use]
    pub fn moment(&self) -> Moment {
        let mut state = self.state.clone();
        state.focus = None;
        Moment {
            state,
            hits: self.hits.clone(),
            top_from: self.top_from,
            projection: self.projection,
            blind: self.blind,
        }
    }

    /// Goes back to `moment`: the next input finds what was on the screen then.
    pub fn go_to(&mut self, moment: &Moment) {
        self.state = moment.state.clone();
        self.hits.clone_from(&moment.hits);
        self.top_from = moment.top_from;
        self.projection = moment.projection;
        self.blind = moment.blind;
        self.touch = TouchTracker::default();
        self.dragging = Dragging::Nothing;
        self.navigator_key = None;
        self.spread = 1.0;
        self.screenshot = false;
    }

    /// Whether it shows and has open what it did at `moment`.
    #[must_use]
    pub fn is_at(&self, moment: &Moment) -> bool {
        self.state == moment.state
    }

    /// What it told the crew when it did not take their last entry.
    #[must_use]
    pub const fn entry_refused(&self) -> Option<&'static str> {
        self.state.refused
    }
}

/// The name of what `command` asks for, without its values.
#[must_use]
pub fn command_name(command: &Command) -> String {
    names::brief(&format!("{command:?}"))
}

const fn reach(act: &Act) -> Reach {
    match act {
        Act::Slide(_) => Reach::Slide,
        Act::Scroll(list, limit_px) => Reach::Drag {
            level: list.is_level(),
            limit_px: *limit_px,
        },
        _ => Reach::Touch,
    }
}
