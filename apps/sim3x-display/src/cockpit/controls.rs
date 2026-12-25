//! Where on the panel the knobs and keys of the cockpit are.
//!
//! A knob that is turned in the cockpit turns the one on the panel, as the mouse wheel over it
//! would, so nothing can be done from the cockpit that cannot be done on the panel.

use sim_glass::{Point, pt};
use sim3x::face::SCREEN;
use sim3x_cockpit::Control;

/// The height of the knobs and keys below the screen.
const BELOW: f32 = 1_056.0;

/// Two corners of the glass on the panel's face, opposite to each other.
pub(super) const fn glass() -> [Point; 2] {
    [
        pt(SCREEN.x, SCREEN.y),
        pt(SCREEN.x + SCREEN.w, SCREEN.y + SCREEN.h),
    ]
}

/// Whether a pixel is on what has these corners, the upper left and the lower right.
pub(super) fn is_between([[left, top], [right, bottom]]: [[f64; 2]; 2], [x, y]: [f64; 2]) -> bool {
    (left..right).contains(&x) && (top..bottom).contains(&y)
}

/// A place on the panel's face where a finger takes hold of `control`.
pub(super) const fn place_of(control: Control) -> Point {
    match control {
        Control::LeftOuter => pt(162.0, BELOW),
        Control::LeftInner => pt(112.0, BELOW),
        Control::RightOuter => pt(1_198.0, BELOW),
        Control::RightInner => pt(1_248.0, BELOW),
        Control::DirectTo => pt(430.0, BELOW),
        Control::Menu => pt(930.0, BELOW),
        Control::Back => pt(1_070.0, BELOW),
        Control::Heading => pt(148.0, 62.0),
        Control::Altitude => pt(970.0, 62.0),
        Control::Autopilot => pt(424.0, 62.0),
        Control::Director => pt(424.0, 114.0),
        Control::HeadingMode => pt(148.0, 139.0),
        Control::NavMode => pt(288.0, 88.0),
        Control::ApproachMode => pt(288.0, 37.0),
        Control::AltitudeMode => pt(970.0, 139.0),
        Control::VerticalSpeedMode => pt(829.0, 139.0),
        Control::VerticalNavMode => pt(829.0, 88.0),
        Control::AirspeedMode => pt(829.0, 37.0),
        Control::Wheel => pt(718.0, 88.0),
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use sim_glass::{Faces, Knob, KnobRing, TouchPhase, UnitInput};
    use sim3x::face::{Face, Worked};
    use sim3x::unit::Key;
    use sim3x_avionics::command::Select;
    use sim3x_avionics::suite::afcs::AfcsKey;

    use super::*;

    fn turned(control: Control) -> Option<Worked> {
        Face::new(Faces::load().unwrap()).scroll(place_of(control), 1)
    }

    fn pressed(control: Control) -> Option<Worked> {
        let mut face = Face::new(Faces::load().unwrap());
        let at = place_of(control);
        assert_eq!(face.finger(1, TouchPhase::Down, at, Duration::ZERO), None);
        face.finger(1, TouchPhase::Up, at, Duration::ZERO)
    }

    #[test]
    fn the_knobs_are_where_they_are_on_the_face() {
        let ring = |knob, ring| {
            Some(Worked::Display(UnitInput::Turn {
                knob,
                ring,
                detents: 1,
            }))
        };
        for (control, expected) in [
            (Control::LeftOuter, ring(Knob::Left, KnobRing::Outer)),
            (Control::LeftInner, ring(Knob::Left, KnobRing::Inner)),
            (Control::RightOuter, ring(Knob::Right, KnobRing::Outer)),
            (Control::RightInner, ring(Knob::Right, KnobRing::Inner)),
            (
                Control::Heading,
                Some(Worked::Select(Select::TurnHeading(1))),
            ),
            (
                Control::Altitude,
                Some(Worked::Select(Select::TurnAltitude(1))),
            ),
            (Control::Wheel, Some(Worked::Autopilot(AfcsKey::Wheel(-1)))),
        ] {
            assert_eq!(turned(control), expected, "{control:?}");
        }
    }

    #[test]
    fn the_keys_are_where_they_are_on_the_face() {
        let key = |key| Some(Worked::Display(UnitInput::Key(key)));
        let knob = |knob| Some(Worked::Display(UnitInput::Press(knob)));
        let mode = |key| Some(Worked::Autopilot(key));
        for (control, expected) in [
            (Control::LeftInner, knob(Knob::Left)),
            (Control::RightInner, knob(Knob::Right)),
            (Control::DirectTo, key(Key::DirectTo)),
            (Control::Menu, key(Key::Menu)),
            (Control::Back, key(Key::Back)),
            (
                Control::Heading,
                Some(Worked::Select(Select::HeadingToCurrent)),
            ),
            (Control::Autopilot, mode(AfcsKey::Autopilot)),
            (Control::Director, mode(AfcsKey::Director)),
            (Control::HeadingMode, mode(AfcsKey::Heading)),
            (Control::NavMode, mode(AfcsKey::Nav)),
            (Control::ApproachMode, mode(AfcsKey::Approach)),
            (Control::AltitudeMode, mode(AfcsKey::Altitude)),
            (Control::VerticalSpeedMode, mode(AfcsKey::VerticalSpeed)),
            (Control::VerticalNavMode, mode(AfcsKey::VerticalNav)),
            (Control::AirspeedMode, mode(AfcsKey::Airspeed)),
        ] {
            assert_eq!(pressed(control), expected, "{control:?}");
        }
    }
}
