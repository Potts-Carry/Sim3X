//! What a hand can do to the unit.

use crate::field::FieldTab;
use crate::home::HomeKey;
use crate::system::{Amount, Setting, SubKey, Switch, SystemKey};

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
    /// A key of the System page.
    System(SystemKey),
    /// A key that leads to a page below one of the System pages.
    Sub(SubKey),
    /// The key of a setting with a list.
    Setting(Setting),
    /// Another list for the field at the right.
    Tab(FieldTab),
    /// A value, by its place in the whole list.
    Choice(usize),
    /// A key that switches something.
    Switch(Switch),
    /// The key of a setting that is typed.
    Amount(Amount),
    /// The key that changes between ahead and behind, or east and west.
    OtherSide,
    /// An arrow beside a level.
    Arrow {
        /// The one that makes it more.
        is_up: bool,
    },
    /// The field at the right.
    Field,
}
