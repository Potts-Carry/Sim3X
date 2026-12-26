//! What a hand or the line can do to the unit.

use sim3x_lines::RadioRequest;

/// A key, or a knob that can be pushed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Key {
    /// The upper of the two keys beside the screen, whose names stand on it.
    UpperSoft,
    /// The lower one.
    LowerSoft,
    /// Exchanges the active and the standby frequency.
    Transfer,
    /// Opens the menu.
    Menu,
    /// Listens to the standby as well.
    Monitor,
    /// The push of the small knob.
    SmallKnob,
    /// The push of the inner one of the double knob.
    DoubleKnob,
}

/// Something done to the unit. Knobs turn by clicks, positive to the right.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Action {
    /// A key goes down.
    Down(Key),
    /// A key is let go.
    Up(Key),
    /// The small knob turns.
    Small(i32),
    /// The outer one of the double knob turns.
    Outer(i32),
    /// The inner one of the double knob turns.
    Inner(i32),
    /// The small knob is turned past its stop.
    PastStop,
    /// The small knob is turned back from behind its stop.
    BackFromStop,
    /// The display asks for something over the line.
    Ask(RadioRequest),
}
