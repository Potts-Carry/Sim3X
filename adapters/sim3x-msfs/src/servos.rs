//! The controls the autopilot's servos move.

use crate::variables::Record;
use crate::wire::Order;

/// The list with what the servos move on it.
pub(crate) const LIST: u32 = 4;
/// The variables the servos move, in the order of [`Controls`].
pub(crate) const MOVED: [(&str, &str); 3] = [
    ("AILERON POSITION", "position"),
    ("ELEVATOR POSITION", "position"),
    ("ELEVATOR TRIM POSITION", "degrees"),
];

/// Where the simulator's controls are to stand.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Controls {
    /// The ailerons: 1 rolls to the right.
    pub aileron: f64,
    /// The elevator: 1 is nose up.
    pub elevator: f64,
    /// The elevator trim tab, degrees, nose up positive.
    pub trim_deg: f64,
}

impl Controls {
    /// The controls as `record` has them.
    #[must_use]
    pub fn of(record: &Record) -> Self {
        let [aileron, elevator, trim_deg] =
            MOVED.map(|(name, _)| record.flight.number(name).unwrap_or_default());
        Self {
            aileron,
            elevator,
            trim_deg,
        }
    }

    /// The order that puts them there.
    pub(crate) fn order(self) -> Order {
        let values = [self.aileron, self.elevator, self.trim_deg];
        Order::set(LIST, &values, "the controls")
    }
}
