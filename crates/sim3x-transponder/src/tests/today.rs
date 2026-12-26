//! The unit beside the transponder that is part of the display today: the same is asked of
//! both, and they do the same but for what the rows say otherwise.

use std::borrow::ToOwned;

use sim3x_avionics::aircraft::c172s;
use sim3x_avionics::command::{Command, RadioCommand};
use sim3x_avionics::demo::World;
use sim3x_avionics::sensed::{AirData, GpsFix, Sensed};
use sim3x_avionics::suite::radios as display;
use sim3x_avionics::{Refusal, Suite, earth::LatLon};

use super::*;

/// Both, told the same.
struct Both {
    suite: Suite,
    unit: Transponder,
    world: World,
}

/// What both are told in one step.
#[derive(Clone, Copy)]
struct Told {
    place: Place,
    altitude_ft: Option<f64>,
    has_position: bool,
    has_answered: bool,
}

const LEVEL: Told = Told {
    place: Place::Air,
    altitude_ft: Some(5_500.0),
    has_position: true,
    has_answered: false,
};

impl Both {
    fn new() -> Self {
        let id = FlightId::new("N12345").unwrap();
        let setup = Setup::default();
        Self {
            suite: Suite::new(c172s("N12345")),
            unit: Transponder::new(setup, Memory::new(&setup, id)),
            world: World::default(),
        }
    }

    fn step(&mut self, told: Told) {
        let fix = told.has_position.then(|| GpsFix {
            at: LatLon::new(39.0, -75.5),
            altitude_ft: Some(5_730.0),
            ground_speed_kt: 110.0,
            track_deg: 270.0,
            accuracy_ft: 12.0,
            ..GpsFix::default()
        });
        let mut sensed = Sensed {
            gps: fix,
            air: told.altitude_ft.map(|feet| AirData {
                pressure_alt_ft: feet,
                ias_kt: 100.0,
                ..AirData::default()
            }),
            on_ground: told.place == Place::Ground,
            ..Sensed::default()
        };
        sensed.navigator.fix = fix;
        sensed.units.replying = told.has_answered;
        self.suite.step(sensed, STEP_S, &self.world);

        let inputs = Inputs {
            display: Some(ToTransponder {
                pressure_altitude: told.altitude_ft.map(altitude),
            }),
            position: told.has_position.then(position),
            has_answered: told.has_answered,
            ..at(told.place)
        };
        self.unit.step(&inputs, STEP_S);
        self.compare();
    }

    fn ask(&mut self, request: TransponderRequest) {
        let command = match request {
            TransponderRequest::Code(code) => RadioCommand::Code(code.get()),
            TransponderRequest::VisualCode => RadioCommand::VisualCode,
            TransponderRequest::Mode(mode) => RadioCommand::Transponder(mode_today(mode)),
            TransponderRequest::Ident => RadioCommand::Ident,
            TransponderRequest::FlightId(id) => RadioCommand::FlightId(id.as_str().to_owned()),
            TransponderRequest::Broadcast(on) => RadioCommand::Broadcast(on),
        };
        let today = self.suite.command(Command::Radio(command), &self.world);
        let expected = match today {
            Ok(()) => Ok(()),
            Err(Refusal::KeyInhibited) => Err(Refused::KeyInhibited),
            Err(other) => panic!("{other:?}"),
        };
        assert_eq!(ask(&mut self.unit, request), expected, "{request:?}");
        self.compare();
    }

    fn compare(&self) {
        let today = &self.suite.radios.transponder;
        let sensed = &self.suite.sensed;
        let now = state(&self.unit);
        assert_eq!(now.code.get(), today.code);
        assert_eq!(mode_today(now.mode), today.mode);
        assert_eq!(now.ident_left.get(), today.ident_s);
        assert_eq!(now.replied, today.replied());
        assert_eq!(now.flight_id.as_str(), today.flight_id);
        assert_eq!(now.broadcasts, today.broadcasts);
        self.compare_operation(today.operation(sensed.on_ground));

        // Today there is one answer for all; that to a selective interrogation is it.
        let answer = self.unit.answer(Interrogation::Selective);
        let answer = answer.map(|answer| display::Reply {
            code: answer.code.get(),
            altitude_ft: answer.altitude.map(PressureAltitude::get),
            ident: answer.ident,
        });
        assert_eq!(answer, today.reply(sensed));

        let sent = self.unit.broadcast();
        let sent = sent.map(|sent| display::Broadcast {
            flight_id: sent.flight_id.as_str().to_owned(),
            at: LatLon::new(sent.latitude.get(), sent.longitude.get()),
            altitude_ft: match sent.altitude {
                Some(BroadcastAltitude::Pressure(altitude)) => Some(altitude.get()),
                // XMD-010: today there is no height in it.
                Some(BroadcastAltitude::Satellite(_)) | None => None,
            },
            on_ground: sent.on_ground,
            ident: sent.ident,
        });
        assert_eq!(sent, today.broadcast(sensed));
    }

    fn compare_operation(&self, today: display::Operation) {
        let now = match self.unit.operation().unwrap() {
            Operation::Standby => display::Operation::Standby,
            Operation::On => display::Operation::On,
            Operation::Ground => display::Operation::Ground,
            Operation::Altitude => display::Operation::Altitude,
        };
        assert_eq!(now, today);
    }
}

const fn mode_today(mode: TransponderMode) -> display::TransponderMode {
    match mode {
        TransponderMode::Standby => display::TransponderMode::Standby,
        TransponderMode::On => display::TransponderMode::On,
        TransponderMode::Altitude => display::TransponderMode::Altitude,
    }
}

// XMD-001 to XMD-005, XMD-008, XMD-009, XMD-011, XMD-012, XMD-015, XMD-019, XCD-013, XCD-015 to
// XCD-017, XCD-019, XCD-020: the rows that have it as today.
#[test]
fn it_does_what_the_display_does_today() {
    let id = |id| TransponderRequest::FlightId(FlightId::new(id).unwrap());
    let requests = [
        TransponderRequest::VisualCode,
        TransponderRequest::Code(code(0o4271)),
        TransponderRequest::Ident,
        TransponderRequest::VisualCode,
        id("OTHER1"),
        TransponderRequest::Mode(ON),
        TransponderRequest::VisualCode,
        TransponderRequest::Mode(STANDBY),
        TransponderRequest::Ident,
        TransponderRequest::Code(code(0)),
        TransponderRequest::Broadcast(false),
        TransponderRequest::Mode(ALTITUDE),
        TransponderRequest::Ident,
        TransponderRequest::Code(Code::VISUAL),
        TransponderRequest::VisualCode,
        TransponderRequest::Broadcast(true),
        id(""),
    ];
    let ground = Told {
        place: Place::Ground,
        ..LEVEL
    };
    let answering = Told {
        has_answered: true,
        ..LEVEL
    };
    let lost = Told {
        altitude_ft: None,
        has_position: false,
        ..LEVEL
    };
    let mut both = Both::new();
    both.step(ground);
    for request in requests {
        both.ask(request);
        for told in [ground, answering, LEVEL, LEVEL, lost, LEVEL, LEVEL] {
            both.step(told);
        }
    }
    for _ in 0..160 {
        both.step(LEVEL);
    }
    assert!(
        !both.unit.is_identifying(),
        "the pulse was followed to its end"
    );
}
