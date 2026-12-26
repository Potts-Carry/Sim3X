//! The simulated ground stations of the data link, for every simulator alike.
//!
//! No simulator has such stations, and where the real ones stand is not published. So they are
//! made up here, the same every time: where they stand, and how far each is heard. What they send
//! is not made up: a [`Reading`] is what the simulator tells of its air at an airport, and
//! [`Reading::report`] only puts it in the code of a weather report.
//!
//! No simulator tells how light it is in the cockpit either: [`on_the_panel_lux`] reckons it from
//! the height of the sun, for the photocell of a display.

mod chance;
mod daylight;
mod ground;
mod horizon;
mod report;

pub use chance::{chance, number};
pub use daylight::on_the_panel_lux;
pub use ground::Ground;
pub use horizon::{Mast, Outlook};
pub use report::{
    CloudLayer, FARTHEST_SM, KNOTS_PER_M_S, METRES_PER_MILE, MOST_STATIONS, Precipitation, Reading,
    clock, day_of_month, reporting,
};
