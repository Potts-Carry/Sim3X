//! Air and ground.

use super::*;

/// Nothing tells of flight but these signs and the ground speed.
fn told(flight: FlightSigns, speed_kt: Option<f64>) -> Inputs {
    let ground_speed = speed_kt.and_then(|speed| GroundSpeed::new(speed).ok());
    Inputs {
        position: Some(PositionReport {
            ground_speed,
            ..position()
        }),
        flight,
        ..at(Place::Air)
    }
}

/// What a unit that is told this takes the aircraft to do.
fn operation(flight: FlightSigns, speed_kt: Option<f64>) -> Operation {
    let mut unit = flying(ALTITUDE);
    unit.step(&told(flight, speed_kt), STEP_S);
    unit.operation().unwrap()
}

// XMD-015
#[test]
fn no_order_puts_it_on_the_ground() {
    for order in every_order() {
        let mut unit = flying(ALTITUDE);
        let done = unit.work(order);
        let ground = Some(Operation::Ground);
        assert_ne!(unit.operation(), ground, "{order:?}: {done:?}");
    }
}

// XMD-016
#[test]
fn it_changes_between_ground_and_air_without_a_key() {
    let mut unit = placed(ALTITUDE, Place::Ground);
    for (place, expected) in [
        (Place::Air, Operation::Altitude),
        (Place::Ground, Operation::Ground),
        (Place::Air, Operation::Altitude),
    ] {
        unit.step(&at(place), STEP_S);
        assert_eq!(unit.operation(), Some(expected));
        assert_eq!(mode(&unit), ALTITUDE);
    }
}

// XMD-020: each source alone, on both sides of its limit.
#[test]
fn any_source_alone_tells_flight_from_ground() {
    let none = FlightSigns::NONE;
    let found = |place| FlightSigns {
        reported: Some(place),
        ..none
    };
    let contact = |place| FlightSigns {
        gear: Some(place),
        ..none
    };
    let airspeed = |kt| FlightSigns {
        airspeed_kt: Some(kt),
        ..none
    };
    let terrain = |ft| FlightSigns {
        above_ground_ft: Some(ft),
        ..none
    };
    let radio = |ft| FlightSigns {
        radio_altitude_ft: Some(ft),
        ..none
    };
    for (ground, air) in [
        ((found(Place::Ground), None), (found(Place::Air), None)),
        ((contact(Place::Ground), None), (contact(Place::Air), None)),
        ((none, Some(49.9)), (none, Some(50.0))),
        ((airspeed(49.9), None), (airspeed(50.0), None)),
        ((terrain(49.9), None), (terrain(50.0), None)),
        ((radio(49.9), None), (radio(50.0), None)),
    ] {
        assert_eq!(operation(ground.0, ground.1), Operation::Ground);
        assert_eq!(operation(air.0, air.1), Operation::Altitude, "{air:?}");
    }
}

// XMD-020: assumed, how sources that differ are weighed.
#[test]
fn what_was_found_goes_before_a_contact_and_that_before_numbers() {
    let signs = FlightSigns {
        reported: Some(Place::Ground),
        gear: Some(Place::Air),
        airspeed_kt: Some(10.0),
        above_ground_ft: Some(900.0),
        radio_altitude_ft: None,
    };
    assert_eq!(operation(signs, Some(10.0)), Operation::Ground);
    let signs = FlightSigns {
        reported: None,
        gear: Some(Place::Ground),
        ..signs
    };
    assert_eq!(operation(signs, Some(120.0)), Operation::Ground);
    // Of the numbers one is enough.
    let signs = FlightSigns {
        gear: None,
        ..signs
    };
    assert_eq!(operation(signs, Some(10.0)), Operation::Altitude);
}

// XMD-020: the limits belong to the kind of aircraft.
#[test]
fn the_limits_of_flight_are_a_setting() {
    let mut unit = unit_with(Setup {
        flight: FlightLimits {
            ground_speed_kt: 20.0,
            ..FlightLimits::default()
        },
        ..Setup::default()
    });
    unit.step(&told(FlightSigns::NONE, Some(30.0)), STEP_S);
    assert_eq!(unit.operation(), Some(Operation::Altitude));
}

// XMD-022
#[test]
fn if_it_cannot_tell_it_counts_as_in_the_air() {
    assert_eq!(operation(FlightSigns::NONE, None), Operation::Altitude);
    let broken = FlightSigns {
        airspeed_kt: Some(f64::NAN),
        above_ground_ft: Some(f64::NEG_INFINITY),
        radio_altitude_ft: Some(f64::INFINITY),
        ..FlightSigns::NONE
    };
    assert_eq!(operation(broken, None), Operation::Altitude);
    // It does not hold on to the ground it was on before.
    let mut unit = placed(ALTITUDE, Place::Ground);
    unit.step(&told(FlightSigns::NONE, None), STEP_S);
    assert_eq!(unit.operation(), Some(Operation::Altitude));
    assert!(!unit.broadcast().unwrap().on_ground);
}

/// A unit on the ground in `mode`, with or without the change on leaving it.
fn waiting(mode: TransponderMode, changes: bool) -> Transponder {
    let mut unit = unit_with(Setup {
        leaves_standby_in_flight: changes,
        ..Setup::default()
    });
    assert_eq!(press(&mut unit, Key::Mode(mode)), Ok(()));
    unit.step(&at(Place::Ground), STEP_S);
    unit
}

// XMD-018, XMD-019
#[test]
fn standby_gives_way_on_leaving_the_ground_only_if_so_set() {
    for (changes, expected) in [(true, ALTITUDE), (false, STANDBY)] {
        let mut unit = waiting(STANDBY, changes);
        run(&mut unit, &at(Place::Ground), 1.0);
        assert_eq!(mode(&unit), STANDBY);
        unit.step(&at(Place::Air), STEP_S);
        assert_eq!(mode(&unit), expected);
    }
    // The row names standby alone.
    let mut unit = waiting(ON, true);
    unit.step(&at(Place::Air), STEP_S);
    assert_eq!(mode(&unit), ON);
}

// XMD-018: chosen in the air, standby stays.
#[test]
fn standby_that_is_chosen_in_flight_stays() {
    let mut unit = waiting(ALTITUDE, true);
    unit.step(&at(Place::Air), STEP_S);
    assert_eq!(press(&mut unit, Key::Mode(STANDBY)), Ok(()));
    run(&mut unit, &at(Place::Air), 5.0);
    assert_eq!(mode(&unit), STANDBY);
}

// XMD-018, XMD-022: assumed, that a loss of every source is no take-off.
#[test]
fn losing_every_source_on_the_ground_does_not_end_standby() {
    let mut unit = waiting(STANDBY, true);
    run(&mut unit, &told(FlightSigns::NONE, None), 1.0);
    assert_eq!(mode(&unit), STANDBY);
    unit.step(&at(Place::Air), STEP_S);
    assert_eq!(mode(&unit), ALTITUDE, "it was on the ground when last seen");
}
