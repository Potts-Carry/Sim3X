//! Where the parts of the list of a flight plan are.

use sim_glass::{Point, pt};

/// How the parts of the list lie, pixels.
pub(super) struct Lies {
    /// Height of the strip of buttons over the list, of a row and of the line of sums.
    pub(super) parts: [f32; 3],
    /// Where the buttons begin over the list, how tall they are, and the width of one at the
    /// left with the room after it.
    pub(super) buttons: [f32; 4],
    /// Where the button of a point begins in its row and how much shorter it is.
    pub(super) point: [f32; 4],
    /// Where the sign, the name and what it is called stand on that button.
    pub(super) lettered: [Point; 3],
    /// Room right of the figures.
    pub(super) beside: f32,
    /// A line round each row.
    pub(super) framed: bool,
}

/// On the panel of a page.
pub(super) const PAGE: Lies = Lies {
    parts: [71.0, 97.0, 31.0],
    buttons: [8.0, 6.0, 59.0, 103.0],
    point: [37.0, 10.0, 193.0, 20.0],
    lettered: [pt(23.5, 25.0), pt(42.5, 23.5), pt(42.5, 55.0)],
    beside: 24.0,
    framed: true,
};
/// On the screen of the external navigator, which is a unit of its own and has less room.
pub(super) const UNIT: Lies = Lies {
    parts: [48.0, 54.0, 26.0],
    buttons: [2.0, 2.0, 44.0, 96.0],
    point: [28.0, 2.0, 222.0, 4.0],
    lettered: [pt(18.0, 17.0), pt(36.0, 17.0), pt(36.0, 38.0)],
    beside: 10.0,
    framed: false,
};
