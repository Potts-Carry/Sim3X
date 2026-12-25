//! What the crew does in the cockpit.

/// Something a hand in the cockpit did. Places are pixels of the picture from its upper left
/// corner.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Said {
    /// A finger, or the mouse with its button down, on the picture.
    Touch {
        /// Whether it goes down, moves or is lifted.
        phase: Phase,
        /// Where.
        at: [f32; 2],
    },
    /// The mouse wheel over the picture.
    Wheel {
        /// Where the mouse is.
        at: [f32; 2],
        /// How far it was turned, away from the hand positive.
        rows: f32,
    },
    /// A knob or a key of the cockpit itself.
    Control(Control, Worked),
}

/// What a finger does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Phase {
    /// It goes down.
    Down = 0,
    /// It moves.
    Move = 1,
    /// It is lifted.
    Up = 2,
    /// It is taken away without having meant anything.
    Cancel = 3,
}

impl Phase {
    pub(crate) fn of(byte: u8) -> Option<Self> {
        [Self::Down, Self::Move, Self::Up, Self::Cancel]
            .into_iter()
            .find(|phase| *phase as u8 == byte)
    }
}

/// What is done with a control.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Worked {
    /// It is pressed.
    Pressed,
    /// It is let go of.
    Released,
    /// It is turned by so many detents, clockwise positive.
    Turned(i8),
}

/// A knob or a key of an aircraft's cockpit that the panel has too.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Control {
    /// The outer ring of the left knob.
    LeftOuter = 0,
    /// The inner ring of the left knob, which can be pressed.
    LeftInner = 1,
    /// The outer ring of the right knob.
    RightOuter = 2,
    /// The inner ring of the right knob, which can be pressed.
    RightInner = 3,
    /// Direct to a waypoint.
    DirectTo = 4,
    /// The menu of the page.
    Menu = 5,
    /// Back to the page before.
    Back = 6,
    /// The knob of the selected heading, which can be pressed.
    Heading = 7,
    /// The knob of the selected altitude.
    Altitude = 8,
    /// The autopilot.
    Autopilot = 9,
    /// The flight director.
    Director = 10,
    /// The heading mode.
    HeadingMode = 11,
    /// The navigation mode.
    NavMode = 12,
    /// The approach mode.
    ApproachMode = 13,
    /// The altitude mode.
    AltitudeMode = 14,
    /// The vertical speed mode.
    VerticalSpeedMode = 15,
    /// The vertical navigation mode.
    VerticalNavMode = 16,
    /// The airspeed mode.
    AirspeedMode = 17,
    /// The wheel that lowers the nose, turned clockwise, and raises it.
    Wheel = 18,
}

impl Control {
    /// Every control.
    pub const ALL: [Self; 19] = [
        Self::LeftOuter,
        Self::LeftInner,
        Self::RightOuter,
        Self::RightInner,
        Self::DirectTo,
        Self::Menu,
        Self::Back,
        Self::Heading,
        Self::Altitude,
        Self::Autopilot,
        Self::Director,
        Self::HeadingMode,
        Self::NavMode,
        Self::ApproachMode,
        Self::AltitudeMode,
        Self::VerticalSpeedMode,
        Self::VerticalNavMode,
        Self::AirspeedMode,
        Self::Wheel,
    ];

    pub(crate) fn of(byte: u8) -> Option<Self> {
        Self::ALL.into_iter().find(|control| *control as u8 == byte)
    }
}
