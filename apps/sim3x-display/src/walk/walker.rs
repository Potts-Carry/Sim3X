//! The way through the display: from what is open at first to all that is reached from there.

mod work;

use std::collections::{HashMap, HashSet, VecDeque};
use std::time::Duration;

use sim_glass::{Faces, UnitFrame};
use sim3x::DisplayUnit;
use sim3x::unit::{Moment, Reach, Touchable, Word, command_name, words};

use super::aboard::{Aboard, Answer};
use super::camera::Camera;
use super::error::WalkError;
use super::report::{Found, Place, Press, Verdict, blanks, label};
use work::{BEZEL, Work};

/// Time that passes on the display's clock between two places: what it asked the database for
/// the one before no longer holds.
const BETWEEN: Duration = Duration::from_secs(6);
/// Of what does the same with other data, such as the entries of a list of airports, so many
/// are pressed.
const ALIKE: usize = 3;
/// The most times a list is drawn on.
const DRAWN_ON: usize = 60;

/// A place that waits to be tried.
struct Stop {
    name: String,
    moment: Moment,
    path: Vec<String>,
}

/// What the display shows.
struct Look {
    frame: UnitFrame,
    moment: Moment,
    words: Vec<Word>,
    fault: String,
}

/// What was pressed in a place.
#[derive(Default)]
struct Tried {
    /// By the numbers of what they do.
    ids: HashSet<u64>,
    names: HashMap<String, usize>,
}

/// Goes through the display.
pub(super) struct Walker<'a, A> {
    pub(super) aboard: &'a mut A,
    pub(super) found: Found,
    unit: DisplayUnit,
    now: Duration,
    most: usize,
    /// Each page and window is tried with one of its tabs, not with all of them.
    is_brief: bool,
    camera: Option<Camera>,
    /// The places that were found.
    known: HashSet<String>,
    /// What stands around the pages and windows, such as the bar along the top, and was
    /// pressed. It does the same in every place.
    around: HashSet<String>,
    waiting: VecDeque<Stop>,
}

impl<'a, A: Aboard> Walker<'a, A> {
    /// One that presses `most` things and takes a picture of each place with the `camera`.
    pub(super) fn new(
        aboard: &'a mut A,
        most: usize,
        camera: Option<Camera>,
    ) -> Result<Self, WalkError> {
        Ok(Self {
            aboard,
            found: Found::default(),
            unit: DisplayUnit::new(Faces::load()?),
            now: BETWEEN,
            most,
            is_brief: false,
            camera,
            known: HashSet::new(),
            around: HashSet::new(),
            waiting: VecDeque::new(),
        })
    }

    /// The same, but it tries each page and window with the tab it is first found with alone.
    #[cfg(test)]
    pub(super) const fn brief(mut self) -> Self {
        self.is_brief = true;
        self
    }

    /// Goes to every place it finds, the nearest first, and tries everything there.
    pub(super) fn walk_blocking(&mut self) -> Result<(), WalkError> {
        self.look()?;
        if self.unit.touchables().is_empty() {
            return Err(WalkError::Dark);
        }
        self.come(self.unit.place(), Vec::new());
        while let Some(stop) = self.waiting.pop_front() {
            self.try_blocking(&stop)?;
        }
        Ok(())
    }

    /// Draws the display as it is now.
    fn look(&mut self) -> Result<Look, WalkError> {
        let (suite, database) = self.aboard.shown().ok_or(WalkError::Lost)?;
        let drawn = self.unit.draw(suite, database, self.now);
        let refused = self.unit.refused().map(|error| error.to_string());
        let (frame, fault) = match drawn {
            Ok(frame) => (frame, refused.unwrap_or_default()),
            Err(error) => (UnitFrame::default(), error.to_string()),
        };
        Ok(Look {
            words: words(&frame),
            frame,
            moment: self.unit.moment(),
            fault,
        })
    }

    /// Remembers the place called `name`, which the display is at, if it is new.
    fn come(&mut self, name: String, path: Vec<String>) {
        let known = match name.split_once(" [") {
            Some((window, _)) if self.is_brief => window,
            _ => &name,
        };
        if self.known.insert(known.to_owned()) {
            self.waiting.push_back(Stop {
                name,
                moment: self.unit.moment(),
                path,
            });
        }
    }

    /// Whether it has pressed as much as it may.
    fn is_tired(&mut self) -> bool {
        self.found.cut_short |= self.found.presses.len() >= self.most;
        self.found.cut_short
    }

    /// Tries everything in a place.
    fn try_blocking(&mut self, stop: &Stop) -> Result<(), WalkError> {
        self.aboard.go_on_blocking()?;
        self.now += BETWEEN;
        self.unit.go_to(&stop.moment);
        let look = self.look()?;
        let number = self.found.places.len();
        let picture = match &mut self.camera {
            Some(camera) => camera.take_blocking(&look.frame, number)?,
            None => String::new(),
        };
        self.found.places.push(Place {
            name: stop.name.clone(),
            path: stop.path.clone(),
            blanks: blanks(&look.frame),
            fault: look.fault.clone(),
            picture,
        });
        let mut tried = Tried::default();
        self.touch_blocking(stop, &look, &mut tried)?;
        self.unit.go_to(&look.moment);
        let lists = self.unit.touchables().into_iter();
        let lists = lists.filter(|list| matches!(list.reach, Reach::Drag { limit_px: 1.., .. }));
        for list in lists.collect::<Vec<_>>() {
            self.draw_on_blocking(stop, &look, &list, &mut tried)?;
        }
        for work in BEZEL {
            self.press_blocking(stop, &look, work, work.name())?;
        }
        Ok(())
    }

    /// Touches everything on the screen of `look` that was not touched in this place before.
    fn touch_blocking(
        &mut self,
        stop: &Stop,
        look: &Look,
        tried: &mut Tried,
    ) -> Result<(), WalkError> {
        self.unit.go_to(&look.moment);
        for thing in self.unit.touchables() {
            let is_dragged = matches!(thing.reach, Reach::Drag { .. });
            let is_known = !thing.own && !self.around.insert(thing.name.clone());
            if is_dragged || is_known || !tried.ids.insert(thing.id) {
                continue;
            }
            let count = tried.names.entry(thing.name.clone()).or_default();
            *count = count.wrapping_add(1);
            // Each choice of a setting is another, though all replace the same group.
            if *count > ALIKE && !thing.name.contains("Set(") {
                continue;
            }
            let name = match *count {
                1 => thing.name.clone(),
                count => format!("{} #{count}", thing.name),
            };
            self.press_blocking(stop, look, &Work::Touch(thing), name)?;
        }
        Ok(())
    }

    /// Draws a list on to its end, and touches what comes up.
    fn draw_on_blocking(
        &mut self,
        stop: &Stop,
        look: &Look,
        list: &Touchable,
        tried: &mut Tried,
    ) -> Result<(), WalkError> {
        let work = Work::Touch(list.clone());
        self.press_blocking(stop, look, &work, list.name.clone())?;
        let mut at = look.moment.clone();
        for _ in 0..DRAWN_ON {
            self.unit.go_to(&at);
            self.input(&work)?;
            if self.unit.is_at(&at) {
                break;
            }
            let further = self.look()?;
            self.touch_blocking(stop, &further, tried)?;
            at = further.moment;
        }
        Ok(())
    }

    /// Has the display take the inputs of `work`, and tells what it asks of the avionics.
    fn input(&mut self, work: &Work) -> Result<Vec<sim3x_avionics::Command>, WalkError> {
        let (suite, database) = self.aboard.shown().ok_or(WalkError::Lost)?;
        let mut commands = Vec::new();
        for input in work.inputs() {
            commands.extend(self.unit.handle(&input, suite, database, self.now));
        }
        Ok(commands)
    }

    /// Goes back to `look`, does `work` there, writes down what came of it and undoes it.
    fn press_blocking(
        &mut self,
        stop: &Stop,
        look: &Look,
        work: &Work,
        name: String,
    ) -> Result<(), WalkError> {
        if self.is_tired() {
            return Ok(());
        }
        self.unit.go_to(&look.moment);
        let from = self.unit.place();
        let commands = self.input(work)?;
        let photographed = self.unit.take_screenshot_request();
        let is_still = !photographed && self.unit.is_at(&look.moment);
        let mut answers = Vec::new();
        for command in commands {
            let name = command_name(&command);
            answers.push((name, self.aboard.ask_blocking(command)));
        }
        let after = self.look()?;
        let to = self.unit.place();
        let seen = Seen {
            has_moved: to != from,
            is_still,
            is_same: after.frame == look.frame && !photographed,
            is_chosen: work.is_chosen(),
            has_refused: self.unit.entry_refused().is_some(),
        };
        let mut said: Vec<String> = Vec::new();
        said.extend(Some(after.fault.clone()).filter(|fault| !fault.is_empty()));
        said.extend(self.unit.entry_refused().map(str::to_owned));
        said.extend(answers.iter().filter_map(|(_, answer)| match answer {
            Answer::Refused(why) => Some(why.clone()),
            Answer::Held(part) => Some((*part).to_owned()),
            _ => None,
        }));
        let results = answers.iter().map(|(_, answer)| answer);
        let verdict = verdict(&after.fault, results, seen);
        let mut path = stop.path.clone();
        path.push(format!("{}: {name}", work.gesture()));
        self.found.presses.push(Press {
            place: stop.name.clone(),
            gesture: work.gesture(),
            label: work
                .rect()
                .map_or_else(String::new, |rect| label(&look.words, rect)),
            name,
            verdict,
            to: to.clone(),
            sent: answers.into_iter().map(|(name, _)| name).collect(),
            said: said.join("; "),
        });
        self.come(to, path);
        self.aboard.put_back_blocking()
    }
}

/// What the display did when something was pressed.
#[derive(Debug, Clone, Copy)]
pub(super) struct Seen {
    /// It is at another place.
    pub(super) has_moved: bool,
    /// It remembers nothing new.
    pub(super) is_still: bool,
    /// Its picture is the same.
    pub(super) is_same: bool,
    /// What was pressed chooses what was chosen already.
    pub(super) is_chosen: bool,
    /// It did not take an entry and said why.
    pub(super) has_refused: bool,
}

/// What came of pressing something, from the `answers` of the avionics and what was `seen`.
pub(super) fn verdict<'a>(
    fault: &str,
    answers: impl Iterator<Item = &'a Answer> + Clone,
    seen: Seen,
) -> Verdict {
    let any = |wanted: fn(&Answer) -> bool| answers.clone().any(wanted);
    if !fault.is_empty() {
        Verdict::Fault
    } else if any(|answer| *answer == Answer::Unanswered) {
        Verdict::Unanswered
    } else if any(|answer| matches!(answer, Answer::Refused(_))) || seen.has_refused {
        Verdict::Refused
    } else if any(|answer| matches!(answer, Answer::Held(_))) {
        Verdict::Held
    } else if seen.has_moved {
        Verdict::Moved
    } else if any(|answer| *answer == Answer::Done) || !(seen.is_same || seen.is_still) {
        Verdict::Changed
    } else if any(|answer| *answer == Answer::AlreadySo) || seen.is_chosen {
        Verdict::Already
    } else if seen.is_still {
        Verdict::Nothing
    } else {
        Verdict::Unseen
    }
}
