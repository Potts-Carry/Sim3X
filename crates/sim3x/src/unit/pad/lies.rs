//! Where the keypads have their keys, from the corner of the window.

use sim_glass::{Rect, pt};

/// Height of every button of a keypad of figures, pixels.
const TALL: f32 = 80.0;
/// Across a round key.
const ACROSS: f32 = 78.0;
/// From one round key to the next, to the right and down.
const PITCH: [f32; 2] = [89.0, 91.0];

/// Where a keypad of figures has its buttons.
pub(super) struct Lies {
    /// Size of the window.
    pub(super) window: [f32; 2],
    /// Width of a button.
    pub(super) wide: f32,
    /// The left sides of the two buttons beside the value.
    head: [f32; 2],
    /// Top of those.
    top: f32,
    /// How far down the middle of the first row of round keys is.
    keys: f32,
    /// The left side of the first button at the foot, how far it is to the next, and how
    /// many there are.
    foot: [f32; 2],
    buttons: u8,
    /// Top of those.
    bottom: f32,
}

/// Page 99: a frequency to talk on.
pub(super) const COM: Lies = Lies {
    window: [549.0, 637.0],
    wide: 112.0,
    head: [43.0, 396.0],
    top: 53.0,
    keys: 198.0,
    foot: [21.0, 132.6],
    buttons: 4,
    bottom: 537.0,
};

/// Page 103: one to navigate by.
pub(super) const NAV: Lies = Lies {
    window: [475.0, 637.0],
    wide: 117.0,
    head: [22.0, 338.0],
    top: 53.0,
    keys: 198.0,
    foot: [45.0, 137.0],
    buttons: 3,
    bottom: 532.0,
};

/// Page 131: the code. The figure has no row for the name of the flight and for what is sent
/// out, so what is above that row is closer together here than there.
pub(super) const CODE: Lies = Lies {
    window: [432.0, 637.0],
    wide: 118.0,
    head: [21.0, 293.0],
    top: 48.0,
    keys: 185.0,
    foot: [21.0, 136.0],
    buttons: 3,
    bottom: 542.0,
};

impl Lies {
    /// The button on the left (0) or on the right (1) of the value.
    pub(super) fn head(&self, window: Rect, right: usize) -> Rect {
        let x = self.head.get(right).copied().unwrap_or_default();
        window.part([x, self.top], [self.wide, TALL])
    }

    /// The middle of what is dialled.
    pub(super) fn dialled(&self, window: Rect) -> sim_glass::Point {
        pt(window.centre().x, window.y + self.top + TALL / 2.0)
    }

    /// The round key `down` rows from the top and `aside` keys from the middle.
    pub(super) fn round(&self, window: Rect, aside: f32, down: u8) -> Rect {
        let [across, on] = PITCH;
        let y = window.y + self.keys + f32::from(down) * on;
        let middle = pt(window.centre().x + aside * across, y);
        Rect::centred(middle, ACROSS, ACROSS)
    }

    /// The button at the foot, counted from the left.
    pub(super) fn foot(&self, window: Rect, index: u8) -> Rect {
        let [left, on] = self.foot;
        let x = left + f32::from(index) * on;
        window.part([x, self.bottom], [self.wide, TALL])
    }

    /// The last button at the foot.
    pub(super) fn last(&self, window: Rect) -> Rect {
        self.foot(window, self.buttons.saturating_sub(1))
    }

    /// The room between the first button at the foot and the last for `count` buttons.
    pub(super) fn between(&self, window: Rect, count: usize, index: usize) -> Rect {
        let [first, last] = [self.foot(window, 0), self.last(window)];
        let gap = self.foot[1] - self.wide;
        let left = first.right() + gap;
        let room = Rect::new(left, first.y, last.x - gap - left, first.h);
        room.cell([count, 1], [index, 0], gap)
    }

    /// The button on the left or on the right above the foot, `up` rows from it.
    pub(super) fn side(&self, window: Rect, right: bool, up: u8) -> Rect {
        let beneath = if right {
            self.last(window)
        } else {
            self.foot(window, 0)
        };
        let y = beneath.y - 100.0 - f32::from(up) * PITCH[1];
        Rect::new(beneath.x, y, beneath.w, beneath.h)
    }
}
