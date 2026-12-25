//! The modes, and what goes out on the air in each.

use super::*;

/// Which interrogations are answered.
fn answered(unit: &Transponder) -> [bool; 4] {
    answers(unit).map(|answer| answer.is_some())
}

// XMD-001, XMD-002, XMD-003
#[test]
fn each_mode_is_reached_from_each_by_its_key_and_from_the_display() {
    for from in EVERY_MODE {
        for to in EVERY_MODE {
            for order in [
                Order::Key(Key::Mode(to)),
                Order::Line(TransponderRequest::Mode(to)),
            ] {
                let mut unit = flying(from);
                assert_eq!(unit.work(order), Ok(()));
                assert_eq!(mode(&unit), to, "from {from:?} by {order:?}");
            }
        }
    }
}

// XMD-004, XMD-005
#[test]
fn in_standby_it_neither_answers_nor_broadcasts() {
    for place in [Place::Ground, Place::Air] {
        let unit = placed(STANDBY, place);
        assert_eq!(unit.operation(), Some(Operation::Standby));
        assert_eq!(answers(&unit), [None; 4]);
        assert_eq!(unit.broadcast(), None);
        assert!(!unit.squitters());
        assert!(state(&unit).broadcasts, "the crew still lets it");
    }
}

// XMD-008
#[test]
fn a_new_code_can_be_entered_in_standby() {
    let mut unit = flying(STANDBY);
    dial(&mut unit, &[4, 2, 7, 1]);
    assert_eq!(code_of(&unit), code(0o4271));
    assert_eq!(mode(&unit), STANDBY);
}

// XMD-009
#[test]
fn in_on_it_answers_with_the_code_and_without_altitude() {
    let unit = flying(ON);
    assert_eq!(unit.operation(), Some(Operation::On));
    let expected = Answer {
        code: Code::VISUAL,
        altitude: None,
        ident: false,
    };
    assert_eq!(answers(&unit), [Some(expected); 4]);
}

// XMD-010
#[test]
fn in_on_the_broadcast_has_the_satellite_height_in_place_of_the_pressure_altitude() {
    let mut unit = flying(ON);
    let sent = unit.broadcast().unwrap();
    let height = position().height.map(BroadcastAltitude::Satellite);
    assert_eq!(sent.altitude, height);
    assert!(height.is_some());

    // The receiver has a position and no height: the pressure altitude does not stand in.
    let mut inputs = at(Place::Air);
    inputs.position = Some(PositionReport {
        height: None,
        ..position()
    });
    unit.step(&inputs, STEP_S);
    assert_eq!(unit.broadcast().unwrap().altitude, None);
}

// XMD-011
#[test]
fn in_the_air_the_answer_for_the_altitude_has_the_pressure_altitude() {
    let unit = flying(ALTITUDE);
    assert_eq!(unit.operation(), Some(Operation::Altitude));
    let [of_code, of_altitude, ..] = answers(&unit).map(Option::unwrap);
    assert_eq!(of_code.code, Code::VISUAL);
    assert_eq!(of_code.altitude, None);
    assert_eq!(of_altitude.altitude, Some(altitude(5_500.0)));
}

// XMD-011: an altitude of zero is one, and none is not zero.
#[test]
fn without_a_pressure_altitude_it_answers_without_one() {
    let line = |feet: Option<f64>| Inputs {
        display: Some(ToTransponder {
            pressure_altitude: feet.map(altitude),
        }),
        ..at(Place::Air)
    };
    let mut unit = flying(ALTITUDE);
    for feet in [Some(0.0), None, Some(-500.0)] {
        unit.step(&line(feet), STEP_S);
        let answer = unit.answer(Interrogation::Altitude).unwrap();
        assert_eq!(answer.altitude, feet.map(altitude));
        let sent = unit.broadcast().unwrap().altitude;
        assert_eq!(
            sent,
            feet.map(altitude).map(BroadcastAltitude::Pressure),
            "the satellite height does not stand in"
        );
    }
    unit.step(
        &Inputs {
            display: None,
            ..at(Place::Air)
        },
        STEP_S,
    );
    let answer = unit.answer(Interrogation::Altitude).unwrap();
    assert_eq!((answer.code, answer.altitude), (Code::VISUAL, None));
}

// XMD-012
#[test]
fn in_the_air_with_altitude_the_position_is_broadcast() {
    let mut unit = flying(ALTITUDE);
    let sent = unit.broadcast().unwrap();
    assert_eq!(sent.flight_id.as_str(), "TEST12");
    assert_eq!(sent.latitude, position().latitude);
    assert_eq!(sent.longitude, position().longitude);
    let feet = BroadcastAltitude::Pressure(altitude(5_500.0));
    assert_eq!(sent.altitude, Some(feet));
    assert!(!sent.on_ground && !sent.ident);

    // Neither without a position nor against the crew's will, and answers go on.
    let request = TransponderRequest::Broadcast(false);
    let mut unwilling = unit;
    assert_eq!(ask(&mut unwilling, request), Ok(()));
    unit.step(
        &Inputs {
            position: None,
            ..at(Place::Air)
        },
        STEP_S,
    );
    for unit in [unwilling, unit] {
        assert_eq!(unit.broadcast(), None);
        assert_eq!(answered(&unit), [true; 4]);
    }
}

// XMD-013, XMD-014, XMD-023
#[test]
fn on_the_ground_with_altitude_it_answers_only_what_is_for_it_alone_and_squitters() {
    let unit = placed(ALTITUDE, Place::Ground);
    assert_eq!(unit.operation(), Some(Operation::Ground));
    assert_eq!(answered(&unit), [false, false, false, true]);
    let answer = unit.answer(Interrogation::Selective).unwrap();
    assert_eq!(answer.altitude, Some(altitude(5_500.0)));
    assert!(unit.squitters());
    assert!(unit.broadcast().unwrap().on_ground);
}

// XMD-023: the row is for every mode, XMD-013 for replies with altitude alone.
#[test]
fn on_the_ground_in_on_it_leaves_only_all_calls_unanswered() {
    let unit = placed(ON, Place::Ground);
    assert_eq!(answered(&unit), [true, true, false, true]);
}
