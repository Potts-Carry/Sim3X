//! The front of the unit.

/// The picture, pixels wide and high (NUN-001).
pub const SCREEN: [u16; 2] = [600, 266];

/// Something on the frame round the picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Part {
    /// The knob for volume and squelch.
    VolumeKnob,
    /// The slot of the card.
    CardSlot,
    /// The sensor for the light in the cockpit.
    LightSensor,
    /// The HOME key.
    HomeKey,
    /// The key for a direct course.
    DirectToKey,
    /// The two knobs on one axis.
    DoubleKnob,
}

/// A side of the frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Edge {
    /// The left one.
    Left,
    /// The right one.
    Right,
}

impl Part {
    /// Every part.
    pub const ALL: [Self; 6] = [
        Self::VolumeKnob,
        Self::CardSlot,
        Self::LightSensor,
        Self::HomeKey,
        Self::DirectToKey,
        Self::DoubleKnob,
    ];

    /// The side it is on (NUN-002). The parts of a side stand in the order of [`Part::ALL`]
    /// from the top.
    pub const fn edge(self) -> Edge {
        match self {
            Self::VolumeKnob | Self::CardSlot | Self::LightSensor => Edge::Left,
            Self::HomeKey | Self::DirectToKey | Self::DoubleKnob => Edge::Right,
        }
    }
}
