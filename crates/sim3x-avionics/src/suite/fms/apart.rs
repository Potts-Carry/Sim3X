//! What the display and the external navigator have of each other: two units, each with a plan of
//! its own.

use alloc::boxed::Box;
use alloc::vec::Vec;

use crate::earth::LatLon;
use crate::suite::vnav::VnavLimit;

use super::{Aboard, FlightPlan, Navigation, NavigatorMessage, NavigatorUnit, WidestScale};

/// What the display tells the navigator all the time.
#[derive(Debug, Clone, Copy)]
pub struct Told<'a> {
    /// How the aircraft flies.
    pub aboard: Aboard<'a>,
    /// What keeps the display from a descent along the plan, as it was at the last step.
    pub no_descent: Option<VnavLimit>,
}

/// What the display hears of the navigator: the part of a [`NavigatorUnit`] that the navigator
/// brings up to date. Whether the line is whole and the navigator can be followed the display
/// judges itself.
#[derive(Debug)]
pub struct NavigatorView<'a> {
    /// Its plan and its guidance.
    pub flown: &'a mut Navigation,
    /// A plan that has come in and waits for an answer.
    pub received: &'a mut Option<Box<FlightPlan>>,
    /// What it tells its crew now.
    pub messages: &'a mut Vec<NavigatorMessage>,
    /// It has a message that its crew has not read.
    pub unread: &'a mut bool,
    /// The widest full scale its crew lets it use.
    pub widest: &'a mut WidestScale,
    /// Where it finds itself.
    pub at: &'a mut Option<LatLon>,
    /// It had power when it was last heard.
    pub was_on: bool,
}

impl NavigatorUnit {
    /// What is heard of it.
    pub(super) fn view(&mut self) -> NavigatorView<'_> {
        NavigatorView {
            was_on: self.is_on(),
            flown: &mut self.flown,
            received: &mut self.received,
            messages: &mut self.messages,
            unread: &mut self.unread,
            widest: &mut self.widest,
            at: &mut self.at,
        }
    }
}
