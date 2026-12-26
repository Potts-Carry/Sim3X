//! What a hand does to the display.

use sim_glass::{Knob, KnobRing, Point, Rect, TouchPhase, UnitInput, pt};
use sim3x::unit::{Key, Reach, Touchable};

/// The part of a list that is drawn on at once: what was at its foot stays in sight.
const DRAWN: f32 = 0.7;
/// Where on a slider a finger comes down, as a part of its width.
const SLID: f32 = 0.3;

/// One thing a hand does.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Work {
    /// Touches, slides or drags something on the screen.
    Touch(Touchable),
    /// Presses a key.
    Key(Key),
    /// Holds a key.
    Hold(Key),
    /// Turns a ring of a knob by a detent, clockwise positive.
    Turn(Knob, KnobRing, i32),
    /// Pushes a knob.
    Push(Knob),
}

/// Everything there is to work around the screen.
pub(super) const BEZEL: &[Work] = &[
    Work::Key(Key::Back),
    Work::Key(Key::Menu),
    Work::Key(Key::DirectTo),
    Work::Key(Key::Nearest),
    Work::Hold(Key::Back),
    Work::Hold(Key::Menu),
    Work::Hold(Key::DirectTo),
    Work::Hold(Key::Nearest),
    Work::Turn(Knob::Left, KnobRing::Inner, 1),
    Work::Turn(Knob::Left, KnobRing::Inner, -1),
    Work::Turn(Knob::Left, KnobRing::Outer, 1),
    Work::Turn(Knob::Left, KnobRing::Outer, -1),
    Work::Push(Knob::Left),
    Work::Turn(Knob::Right, KnobRing::Inner, 1),
    Work::Turn(Knob::Right, KnobRing::Inner, -1),
    Work::Turn(Knob::Right, KnobRing::Outer, 1),
    Work::Turn(Knob::Right, KnobRing::Outer, -1),
    Work::Push(Knob::Right),
];

impl Work {
    pub(super) const fn gesture(&self) -> &'static str {
        match self {
            Self::Touch(thing) => match thing.reach {
                Reach::Touch => "touch",
                Reach::Slide => "slide",
                Reach::Drag { .. } => "drag",
            },
            Self::Key(_) => "key",
            Self::Hold(_) => "hold",
            Self::Turn(..) => "turn",
            Self::Push(_) => "push",
        }
    }

    pub(super) fn name(&self) -> String {
        match self {
            Self::Touch(thing) => thing.name.clone(),
            Self::Key(key) | Self::Hold(key) => format!("{key:?}"),
            Self::Turn(knob, ring, detents) => format!("{knob:?} {ring:?} {detents:+}"),
            Self::Push(knob) => format!("{knob:?}"),
        }
    }

    /// The part of the screen it is done to.
    pub(super) const fn rect(&self) -> Option<Rect> {
        match self {
            // What is lettered in a whole list is no name of the list.
            Self::Touch(thing) if !matches!(thing.reach, Reach::Drag { .. }) => Some(thing.rect),
            _ => None,
        }
    }

    /// It chooses what is chosen already.
    pub(super) const fn is_chosen(&self) -> bool {
        matches!(self, Self::Touch(thing) if thing.chosen)
    }

    pub(super) fn inputs(&self) -> Vec<UnitInput<Key>> {
        match self {
            Self::Touch(thing) => finger(&way(thing)),
            Self::Key(key) => vec![UnitInput::Key(*key)],
            Self::Hold(key) => vec![UnitInput::HoldKey(*key)],
            Self::Turn(knob, ring, detents) => vec![UnitInput::Turn {
                knob: *knob,
                ring: *ring,
                detents: *detents,
            }],
            Self::Push(knob) => vec![UnitInput::Press(*knob)],
        }
    }
}

/// The places a finger goes through to work `thing`.
fn way(thing: &Touchable) -> Vec<Point> {
    let (at, rect) = (thing.at, thing.rect);
    match thing.reach {
        Reach::Touch => vec![at],
        Reach::Slide => vec![pt(rect.x + rect.w * SLID, at.y)],
        Reach::Drag { level: true, .. } => vec![at, pt(at.x - rect.w * DRAWN, at.y)],
        Reach::Drag { level: false, .. } => vec![at, pt(at.x, at.y - rect.h * DRAWN)],
    }
}

/// A finger that comes down at the first of `places` and lifts at the last.
fn finger(places: &[Point]) -> Vec<UnitInput<Key>> {
    let touch = |phase, at: &Point| UnitInput::Touch {
        finger: 0,
        phase,
        at: *at,
    };
    let down = places.first().map(|at| touch(TouchPhase::Down, at));
    let moved = places.iter().skip(1).map(|at| touch(TouchPhase::Move, at));
    let up = places.last().map(|at| touch(TouchPhase::Up, at));
    down.into_iter().chain(moved).chain(up).collect()
}
