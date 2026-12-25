//! The horizon and the eye that sees the terrain agree about every direction.

use sim_glass::Rect;
use sim3x_avionics::demo::Flier;

use super::super::Layout;
use super::*;

/// The eye and the horizon of an aircraft held in an attitude.
fn held(roll_deg: f64, pitch_deg: f64) -> (Eye, Horizon) {
    let mut flier = Flier::at(270.0, 9.0, 90.0);
    flier.hands = Some([roll_deg, pitch_deg]);
    (flier.roll_deg, flier.pitch_deg) = (roll_deg, pitch_deg);
    flier.fly(0.1);
    let at = Layout::new(Rect::new(157.0, 60.0, 1_123.0, 684.0));
    let eye = Eye::of(&flier.suite, &at).unwrap();
    let attitude = flier.suite.sensed.attitude.unwrap();
    let horizon = Horizon::of(at.centre, &attitude, Some(&eye));
    (eye, horizon)
}

const ATTITUDES: [[f64; 2]; 8] = [
    [0.0, 0.0],
    [0.0, 15.0],
    [0.0, 20.0],
    [0.0, -15.0],
    [30.0, 20.0],
    [-45.0, -20.0],
    [60.0, 32.0],
    [0.0, 50.0],
];

#[test]
fn a_pitch_lies_where_the_eye_sees_it() {
    for [roll, pitch] in ATTITUDES {
        let (eye, horizon) = held(roll, pitch);
        for up in (-60..=60_i8).step_by(5).map(f32::from) {
            let Some(seen) = eye.sight(0.0, f64::from(up)) else {
                continue;
            };
            let placed = horizon.place(0.0, up);
            let apart = (placed.x - seen.x).hypot(placed.y - seen.y);
            assert!(
                apart < 0.1,
                "{up} up in {roll} {pitch}: {placed:?} {seen:?}"
            );
        }
    }
}

#[test]
fn a_place_in_the_view_has_the_direction_the_eye_sees_there() {
    for [roll, pitch] in ATTITUDES {
        let (eye, horizon) = held(roll, pitch);
        for [x, y] in [[0.0, 0.0], [540.0, -190.0], [-540.0, 480.0], [200.0, 480.0]] {
            let at = pt(horizon.centre.x + x, horizon.centre.y + y);
            let [right, up] = horizon.direction(at).map(f64::from);
            let seen = eye.sight(right, up).unwrap();
            let apart = (at.x - seen.x).hypot(at.y - seen.y);
            assert!(apart < 0.1, "{at:?} in {roll} {pitch}: {seen:?}");
        }
    }
}

#[test]
fn pitches_lie_evenly_on_the_plain_sky_and_ground() {
    for [roll, pitch] in ATTITUDES {
        let horizon = Horizon {
            seen: false,
            ..held(roll, pitch).1
        };
        for up in (-85..=85_i8).step_by(5).map(f32::from) {
            let (a, b) = (horizon.place(0.0, up), horizon.place(0.0, up + 5.0));
            assert!(((a.x - b.x).hypot(a.y - b.y) - 31.9).abs() < 0.01);
            let [_, back] = horizon.direction(horizon.place(70.0, up));
            assert!((back - up).abs() < 0.01, "{up} in {roll} {pitch}: {back}");
        }
        let nose = horizon.place(0.0, horizon.pitch);
        assert_eq!([nose.x, nose.y], [horizon.centre.x, horizon.centre.y]);
    }
}
