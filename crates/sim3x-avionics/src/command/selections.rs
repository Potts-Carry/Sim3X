//! What a pilot selects.

use serde::{Deserialize, Serialize};

/// Changes a selection.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Select {
    /// The heading, magnetic degrees.
    Heading(f64),
    /// Turns the heading, in clicks.
    TurnHeading(i32),
    /// The heading to the present heading.
    HeadingToCurrent,
    /// The altitude, feet.
    Altitude(f64),
    /// Turns the altitude, in clicks.
    TurnAltitude(i32),
    /// The altitude to the present altitude.
    AltitudeToCurrent,
    /// The altimeter setting, inches of mercury.
    Baro(f64),
    /// Turns the altimeter setting, in clicks.
    TurnBaro(i32),
    /// The altimeter setting that shows the elevation of the field the aircraft is on.
    BaroForField,
    /// The course, magnetic degrees.
    Course(f64),
    /// Turns the course, in clicks.
    TurnCourse(i32),
    /// The course that centres the needle.
    CentreCourse,
    /// The minimums, feet.
    Minimums(Option<f64>),
    /// Forgets the recorded accelerations.
    ResetG,
    /// Whether an autopilot of another maker is turned along the plan in place of onto the
    /// selected heading.
    GpsSteering(bool),
}
