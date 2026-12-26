//! Envelope protection at the trims, against the hand of a pilot.

use sim3x_avionics::sensed::Yoke;
use sim3x_avionics::suite::afcs::{Commands, EnvelopePush, Push, ServoCommands};

use super::Aircraft;
use crate::servos::TRIMMED;
use crate::{Moved, Servos, Trims, sense};

const DT_S: f64 = 0.02;

/// A push down against a nose too high, and to the left against a bank to the right.
fn pushing(strength: f64) -> ServoCommands {
    let toward = |toward_deg| {
        Some(Push {
            toward_deg,
            strength,
        })
    };
    ServoCommands {
        push: EnvelopePush {
            roll: toward(30.0),
            pitch: toward(15.0),
        },
        ..ServoCommands::default()
    }
}

/// Steeply banked with the nose too high, and trimmed to 3 degrees.
fn steep() -> Aircraft {
    let mut aircraft = Aircraft::flying();
    aircraft.set("PLANE BANK DEGREES", -55.0);
    aircraft.set("PLANE PITCH DEGREES", -25.0);
    aircraft.set("AILERON TRIM PCT", 0.02);
    aircraft
}

const TRIMMED_BY_HAND: Trims = Trims {
    aileron: 0.02,
    elevator_deg: 3.0,
};

/// Puts the trims where the servos want them, as the simulator does.
fn take(aircraft: &mut Aircraft, moved: Moved) {
    let [(elevator, _), (aileron, _)] = TRIMMED;
    aircraft.set(elevator, moved.trims.elevator_deg);
    aircraft.set(aileron, moved.trims.aileron);
}

fn drive(
    servos: &mut Servos,
    aircraft: &mut Aircraft,
    (asked, yoke): (&ServoCommands, Yoke),
) -> Option<Moved> {
    let record = aircraft.record();
    let sensed = sense(&record, servos.report(yoke), 60.0);
    let moved = servos.drive(&record, (asked, yoke), &sensed, DT_S);
    if let Some(moved) = moved {
        take(aircraft, moved);
    }
    moved
}

/// Pushes for some seconds, and gives what the trims came to.
fn pushed(servos: &mut Servos, aircraft: &mut Aircraft) -> Moved {
    let asked = pushing(1.0);
    let mut last = Moved::default();
    for _ in 0..500 {
        last = drive(servos, aircraft, (&asked, Yoke::default())).unwrap();
        assert_eq!(last.yoke, None, "the hand is left alone");
        assert_eq!(last.free, Some(TRIMMED_BY_HAND));
    }
    last
}

#[test]
fn a_push_works_through_the_trims_and_takes_no_more_than_its_share() {
    let (mut servos, mut aircraft) = (Servos::default(), steep());
    let moved = pushed(&mut servos, &mut aircraft);
    assert!((moved.trims.aileron - (0.02 - 0.1)).abs() < 1e-9);
    // A tenth of the elevator, of which a degree of trim is worth 0.041.
    let elevator_deg = 3.0 - 0.1 / 0.041;
    assert!((moved.trims.elevator_deg - elevator_deg).abs() < 1e-9);
    assert_eq!(moved.orders().len(), 1);
    assert_eq!(moved.orders()[0].about(), "the trims");
}

#[test]
fn a_push_stops_where_the_trim_does() {
    let (mut servos, mut aircraft) = (Servos::default(), steep());
    aircraft.set("ELEVATOR TRIM DOWN LIMIT", 1.0);
    // Both are nearly there already.
    aircraft.set("ELEVATOR TRIM POSITION", -0.5);
    aircraft.set("AILERON TRIM PCT", -0.95);
    let asked = pushing(1.0);
    let mut moved = Moved::default();
    for _ in 0..500 {
        moved = drive(&mut servos, &mut aircraft, (&asked, Yoke::default())).unwrap();
    }
    let ends = Trims {
        aileron: -1.0,
        elevator_deg: -1.0,
    };
    assert_eq!(moved.trims, ends);
}

#[test]
fn a_push_that_ends_leaves_the_trims_where_the_pilot_had_them() {
    let ends: [(&str, ServoCommands, Yoke); 2] = [
        ("over", ServoCommands::default(), Yoke::default()),
        (
            "disconnected",
            pushing(1.0),
            Yoke {
                disconnect: true,
                trim: 0,
            },
        ),
    ];
    for (why, asked, yoke) in ends {
        let (mut servos, mut aircraft) = (Servos::default(), steep());
        pushed(&mut servos, &mut aircraft);
        let moved = drive(&mut servos, &mut aircraft, (&asked, yoke)).unwrap();
        assert_eq!((moved.yoke, moved.trims), (None, TRIMMED_BY_HAND), "{why}");
        let after = drive(&mut servos, &mut aircraft, (&asked, yoke));
        assert_eq!(after, None, "{why}: the pilot has them alone");
    }
}

/// An aircraft that does not follow is not trimmed for ever: the pilot could not trim it.
#[test]
fn trims_that_do_not_come_back_are_left_alone_after_a_second() {
    let (mut servos, mut aircraft) = (Servos::default(), steep());
    pushed(&mut servos, &mut aircraft);
    let nothing = (&ServoCommands::default(), Yoke::default());
    let record = aircraft.record();
    let sensed = sense(&record, servos.report(nothing.1), 60.0);
    let sent = (0..500)
        .take_while(|_| servos.drive(&record, nothing, &sensed, DT_S).is_some())
        .count();
    assert!((45..=51).contains(&sent), "{sent}");
}

#[test]
fn nobody_pushes_while_the_simulators_own_autopilot_flies() {
    let (mut servos, mut aircraft) = (Servos::default(), steep());
    pushed(&mut servos, &mut aircraft);
    aircraft.set("AUTOPILOT MASTER", 1.0);
    let asked = (&pushing(1.0), Yoke::default());
    let moved = drive(&mut servos, &mut aircraft, asked).unwrap();
    assert_eq!(moved.trims, TRIMMED_BY_HAND);
    assert_eq!(drive(&mut servos, &mut aircraft, asked), None);
}

/// The autopilot begins with what the hand and the push held together, and the trims are back.
#[test]
fn an_autopilot_that_engages_out_of_a_push_takes_all_controls_as_they_are() {
    let (mut servos, mut aircraft) = (Servos::default(), steep());
    // A push that the autopilot's servos can hold as well.
    let asked = pushing(0.4);
    for _ in 0..500 {
        drive(&mut servos, &mut aircraft, (&asked, Yoke::default())).unwrap();
    }
    let follow = ServoCommands {
        follow: Some(Commands {
            roll_deg: 55.0,
            pitch_deg: 25.0,
        }),
        ..ServoCommands::default()
    };
    let moved = drive(&mut servos, &mut aircraft, (&follow, Yoke::default())).unwrap();
    let [aileron, elevator] = moved.yoke.unwrap();
    assert!((aileron - (0.02 - 0.1)).abs() < 0.01, "{aileron}");
    assert!((elevator - (-0.05 - 0.1)).abs() < 0.01, "{elevator}");
    assert_eq!(moved.trims.aileron, 0.02);
    assert!((moved.trims.elevator_deg - 3.0).abs() < 0.1);
    let abouts: Vec<_> = moved
        .orders()
        .iter()
        .map(|one| one.about().to_owned())
        .collect();
    assert_eq!(abouts, ["the controls", "the trims"]);
}

/// The host is told to stop, the simulator stands still, or nothing is heard of it.
#[test]
fn a_push_that_is_broken_off_is_taken_back() {
    let (mut servos, mut aircraft) = (Servos::default(), steep());
    let moved = pushed(&mut servos, &mut aircraft);
    let back = Moved {
        yoke: None,
        trims: TRIMMED_BY_HAND,
        free: Some(TRIMMED_BY_HAND),
    };
    assert_eq!(moved.released(), back.orders());
    servos.rest();
    let nothing = (&ServoCommands::default(), Yoke::default());
    let moved = drive(&mut servos, &mut aircraft, nothing).unwrap();
    assert_eq!(moved.trims, TRIMMED_BY_HAND);
    assert_eq!(drive(&mut servos, &mut aircraft, nothing), None);
}

/// After the trim switch alone there is nothing to let go of.
#[test]
fn the_trim_switch_leaves_the_yoke_to_the_pilot() {
    let (mut servos, mut aircraft) = (Servos::default(), steep());
    let yoke = Yoke {
        disconnect: false,
        trim: 1,
    };
    let asked = (&ServoCommands::default(), yoke);
    let moved = drive(&mut servos, &mut aircraft, asked).unwrap();
    assert_eq!(moved.yoke, None);
    assert_eq!(moved.released(), []);
}
