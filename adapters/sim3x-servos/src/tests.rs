//! What the servos do whichever simulator they are in. How they fly an aircraft is tested
//! with the adapters.

use sim3x_avionics::sensed::{Attitude, Sensed, Yoke};
use sim3x_avionics::suite::afcs::{Commands, ServoCommands};

use crate::{Controls, Gains, Servos};

fn level() -> Sensed {
    Sensed {
        attitude: Some(Attitude::default()),
        ..Sensed::default()
    }
}

fn asked(roll_deg: f64, pitch_deg: f64) -> ServoCommands {
    ServoCommands {
        follow: Some(Commands {
            roll_deg,
            pitch_deg,
        }),
        ..ServoCommands::default()
    }
}

#[test]
fn right_and_nose_up_are_positive() {
    let mut servos = Servos::new(Gains::LIGHT_AIRCRAFT);
    let at = (&level(), Controls::default());
    let moved = servos
        .drive(&asked(10.0, 5.0), Yoke::default(), at, 0.02)
        .unwrap();
    assert!(moved.roll > 0.0 && moved.pitch > 0.0, "{moved:?}");
    let nose_up = Yoke {
        disconnect: false,
        trim: 1,
    };
    let trimmed = Servos::new(Gains::LIGHT_AIRCRAFT)
        .drive(&ServoCommands::default(), nose_up, at, 0.5)
        .unwrap();
    assert!((trimmed.trim - 0.03).abs() < 1e-12, "{trimmed:?}");
    assert_eq!([trimmed.roll, trimmed.pitch], [0.0; 2]);
    let failed = ServoCommands {
        trim_dead: true,
        ..ServoCommands::default()
    };
    let moved = Servos::new(Gains::LIGHT_AIRCRAFT).drive(&failed, nose_up, at, 0.5);
    assert_eq!(moved, None, "a failed autopilot takes the switch with it");
}

#[test]
fn the_gains_given_are_those_it_works_with() {
    let weak = Gains {
        roll: [0.01, 0.0],
        most: 0.05,
        ..Gains::LIGHT_AIRCRAFT
    };
    let at = (&level(), Controls::default());
    let put = |roll_deg| {
        let moved = Servos::new(weak).drive(&asked(roll_deg, 0.0), Yoke::default(), at, 0.02);
        moved.unwrap().roll
    };
    assert!((put(2.0) - 0.024).abs() < 1e-12);
    assert_eq!(put(40.0), 0.05, "no more than the most");
}

#[test]
fn without_an_attitude_the_pilot_has_the_controls() {
    let mut servos = Servos::new(Gains::LIGHT_AIRCRAFT);
    let blind = (&Sensed::default(), Controls::default());
    let moved = servos.drive(&asked(10.0, 5.0), Yoke::default(), blind, 0.02);
    assert_eq!(moved, None);
}
