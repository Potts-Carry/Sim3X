//! What reaches the unit.

use sim3x_lines::{Direction, PressureAltitude};

use crate::database::Card;
use crate::position::Satellites;

/// Everything the unit is told in one step. What is absent here is missing, whatever was there
/// a step before.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Inputs {
    /// It has its supply. Whoever has the supply judges its volts and rides through short
    /// gaps.
    pub is_fed: bool,
    /// The radio for speech has its own (NFL-020).
    pub is_com_fed: bool,
    /// The card in the slot.
    pub card: Option<Card>,
    /// What the receiver for satellites tells.
    pub satellites: Satellites,
    /// The magnetic heading, from the display.
    pub heading: Option<Direction>,
    /// The pressure altitude, from the display.
    pub pressure_altitude: Option<PressureAltitude>,
    /// The course that is selected at the display.
    pub selected_course: Option<Direction>,
    /// The talk key is held.
    pub talks: bool,
    /// The tables say that the variation is not to be relied on here.
    pub is_variation_unsure: bool,
    /// What is wrong with the unit.
    pub faults: Faults,
}

impl Inputs {
    /// A unit with its supply or without that is told nothing else, and has nothing wrong.
    pub const fn only(is_fed: bool) -> Self {
        Self {
            is_fed,
            is_com_fed: is_fed,
            card: None,
            satellites: Satellites::NONE,
            heading: None,
            pressure_altitude: None,
            selected_course: None,
            talks: false,
            is_variation_unsure: false,
            faults: Faults::NONE,
        }
    }
}

/// What the unit finds wrong with itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Faults {
    /// The picture is gone.
    pub picture: bool,
    /// The display is so hot that its light is reduced.
    pub hot: bool,
    /// The fan has power and does not turn as it should.
    pub fan: bool,
    /// The output for a main flag of the course indicator was switched off, since it took too
    /// much current.
    pub flag_output: bool,
    /// The module with the configuration cannot be reached.
    pub configuration: bool,
    /// The calibration is lost.
    pub calibration: bool,
    /// What is wrong with the card inside the unit.
    pub inner_card: Option<InnerCardFault>,
    /// The radio for speech.
    pub com: ComFaults,
    /// The receiver for navigation.
    pub nav: ReceiverFaults,
    /// The receiver for the glide slope.
    pub glideslope: ReceiverFaults,
    /// The receiver for satellites.
    pub satellites: ReceiverFaults,
    /// The battery of its clock is low.
    pub clock_battery: bool,
}

impl Faults {
    /// Nothing.
    pub const NONE: Self = Self {
        picture: false,
        hot: false,
        fan: false,
        flag_output: false,
        configuration: false,
        calibration: false,
        inner_card: None,
        com: ComFaults {
            is_silent: false,
            is_hot: false,
            is_low: false,
            needs_service: false,
        },
        nav: ReceiverFaults::NONE,
        glideslope: ReceiverFaults::NONE,
        satellites: ReceiverFaults::NONE,
        clock_battery: false,
    };
}

/// What is wrong with the card inside the unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InnerCardFault {
    /// It has an error.
    Error,
    /// It has failed or is gone.
    Missing,
}

/// What is wrong with the radio for speech.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ComFaults {
    /// It does not answer the rest of the unit.
    pub is_silent: bool,
    /// It is too hot.
    pub is_hot: bool,
    /// Its supply is too low.
    pub is_low: bool,
    /// It asks for service, and may go on working.
    pub needs_service: bool,
}

/// What is wrong with a receiver.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReceiverFaults {
    /// It does not answer the rest of the unit.
    pub is_silent: bool,
    /// It asks for service, and may go on working.
    pub needs_service: bool,
}

impl ReceiverFaults {
    /// Nothing.
    pub const NONE: Self = Self {
        is_silent: false,
        needs_service: false,
    };
}
