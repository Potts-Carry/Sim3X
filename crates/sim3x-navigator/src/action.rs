//! What a hand can do to the unit.

use crate::home::HomeKey;

/// A key of the frame, or a knob that can be pressed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Key {
    /// The HOME key.
    Home,
    /// The key for a direct course.
    DirectTo,
    /// The press of the volume knob.
    VolumeKnob,
    /// The press of the small one of the double knob.
    SmallKnob,
}

/// Something done to the unit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Action {
    /// A key goes down.
    Down(Key),
    /// A key is let go.
    Up(Key),
    /// The picture is touched.
    Touch(Touch),
}

/// What is touched on the picture. Whoever draws it knows where each of them stands.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Touch {
    /// Any place, on a page that has no keys.
    Anywhere,
    /// 'Continue'.
    Continue,
    /// 'Back', or 'Cancel' in its place.
    Back,
    /// 'MSG'.
    Messages,
    /// 'Up'.
    Up,
    /// 'Down'.
    Down,
    /// A list is dragged, so many of its rows further down. A negative number goes back up.
    Drag(i32),
    /// A key of the Home page.
    Home(HomeKey),
    /// A figure of the keypad, 0 to 9.
    Digit(u8),
    /// The point of the keypad.
    Point,
    /// The key that erases.
    Erase,
    /// 'Enter'.
    Enter,
    /// 'Update'.
    Update,
    /// A database in the list of updates, by its place there, which is taken or left out.
    Choose(usize),
    /// 'Fuel on Board'.
    FuelOnBoard,
    /// 'Fuel Flow'.
    FuelFlow,
    /// 'Full'.
    Full,
    /// 'Tabs'.
    Tabs,
    /// 'Set Full/Tabs'.
    SetCapacities,
    /// The key of the full capacity.
    FullCapacity,
    /// The key of the capacity up to the tabs.
    TabCapacity,
}
