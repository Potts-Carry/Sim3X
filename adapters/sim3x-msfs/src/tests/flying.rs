//! What is flown, and what is not.

use sim3x_avionics::sensed::Yoke;
use sim3x_avionics::suite::afcs::{Commands, ServoCommands};

use super::{Aircraft, begun, event};
use crate::variables::List;
use crate::wire::{Data, Kind, Message};
use crate::{Moved, News, Servos, Session, Trims, sense};

fn clock(news: &News) -> Option<f64> {
    match news {
        News::Record(record) => record.clock_s(),
        _ => None,
    }
}

#[test]
fn the_menus_are_no_flight() {
    let aircraft = Aircraft::flying();
    let mut session = Session::default();
    assert_eq!(session.take(aircraft.frame()), News::Nothing, "not begun");
    session.take(event(101, 1));
    assert_eq!(clock(&session.take(aircraft.frame())), Some(0.0));
    let mut menu = aircraft.clone();
    // The flight is ended, and the menus begin a simulation of their own.
    session.take(event(101, 0));
    assert_eq!(session.take(aircraft.frame()), News::Nothing, "ended");
    session.take(event(101, 1));
    // The first menu, and the one of the aircraft. The simulation runs in both.
    for camera in [32.0, 12.0] {
        menu.set("CAMERA STATE", camera);
        session.take(event(102, 8));
        assert_eq!(session.take(menu.frame()), News::Nothing);
    }
    assert!(!session.is_paused(), "there is no flight to go on with");
    session.take(event(102, 0));
    assert_eq!(session.take(menu.frame()), News::Nothing);
    assert_eq!(
        clock(&session.take(aircraft.frame())),
        Some(0.0),
        "the next"
    );
}

/// The cameras are those a session showed, 29 for a moment on the way in and out.
#[test]
fn the_menu_over_a_flight_only_holds_it() {
    let mut aircraft = Aircraft::flying();
    let mut session = begun();
    aircraft.set("SIMULATION TIME", 100.0);
    session.take(aircraft.frame());
    let mut menu = aircraft.clone();
    session.take(event(102, 8));
    for camera in [29.0, 34.0, 32.0, 29.0] {
        menu.set("CAMERA STATE", camera);
        assert_eq!(session.take(menu.frame()), News::Paused, "camera {camera}");
        assert!(session.is_paused());
    }
    session.take(event(102, 0));
    aircraft.set("SIMULATION TIME", 100.05);
    let on = clock(&session.take(aircraft.frame())).unwrap();
    assert!((on - 0.05).abs() < 1e-9, "it goes on where it was");
    session.take(event(102, 8));
    session.take(event(101, 0));
    assert!(!session.is_paused(), "left out of the menu");
    assert_eq!(session.take(menu.frame()), News::Nothing);
}

#[test]
fn time_that_is_not_flown_does_not_count() {
    let mut aircraft = Aircraft::flying();
    let mut session = begun();
    let mut at = |session: &mut Session, clock_s: f64, slewed: f64| {
        aircraft.set("SIMULATION TIME", clock_s);
        aircraft.set("IS SLEW ACTIVE", slewed);
        session.take(aircraft.frame())
    };
    assert_eq!(clock(&at(&mut session, 100.0, 0.0)), Some(0.0));
    assert_eq!(clock(&at(&mut session, 100.5, 0.0)), Some(0.5));
    session.take(event(102, 4));
    assert!(session.is_paused());
    assert_eq!(
        at(&mut session, 160.0, 0.0),
        News::Paused,
        "held in the air"
    );
    session.take(event(102, 0));
    assert_eq!(clock(&at(&mut session, 160.5, 0.0)), Some(1.0));
    assert_eq!(at(&mut session, 170.0, 1.0), News::Paused, "moved by hand");
    assert_eq!(clock(&at(&mut session, 170.25, 0.0)), Some(1.25));
    // At four times the speed the frames are further apart, and all is flown.
    assert_eq!(clock(&at(&mut session, 171.25, 0.0)), Some(2.25));
    assert_eq!(
        clock(&at(&mut session, 3.0, 0.0)),
        Some(0.0),
        "started anew"
    );
}

#[test]
fn a_frame_without_a_clock_is_none() {
    let mut aircraft = Aircraft::flying();
    aircraft.numbers.remove("SIMULATION TIME");
    assert_eq!(begun().take(aircraft.frame()), News::Nothing);
}

#[test]
fn the_aircraft_around_are_heard_once_all_are_told_of() {
    let mut session = begun();
    // Which one is the user's is known from the first frame on.
    session.take(Aircraft::flying().frame());
    let other = |ident: &str| {
        let mut other = Aircraft {
            object: Some(541_000),
            ..Aircraft::default()
        };
        for (name, value) in [
            ("PLANE LATITUDE", 39.2),
            ("PLANE LONGITUDE", -75.4),
            ("PLANE ALTITUDE", 4_100.0),
            ("VELOCITY WORLD Y", -10.0),
            ("PLANE HEADING DEGREES TRUE", 210.0),
        ] {
            other.set(name, value);
        }
        let ident = ("ATC ID".to_owned(), ident.to_owned());
        other.words.extend([ident]);
        other
    };
    let mut heard = |ident: &str, entry| {
        session.take(other(ident).around(entry));
        match session.take(Aircraft::flying().frame()) {
            News::Record(record) => record.traffic,
            news => panic!("{news:?}"),
        }
    };
    assert!(heard("N77", [1, 2]).is_empty());
    let all = heard("N78", [2, 2]);
    let idents: Vec<&str> = all.iter().map(|one| one.ident.as_str()).collect();
    assert_eq!(idents, ["N77", "N78"]);
    assert_eq!((all[0].altitude_ft, all[0].vs_fpm), (Some(4_100.0), -600.0));
    let after = heard("N78", [1, 1]);
    assert_eq!(after.len(), 1, "the other is gone");
}

/// The track of another aircraft that goes so many feet a second east and north, with its nose
/// to the south-west.
fn track_of(velocity: Option<[f64; 2]>) -> Option<f64> {
    let mut other = Aircraft {
        object: Some(541_000),
        ..Aircraft::default()
    };
    other.set("PLANE LATITUDE", 39.2);
    other.set("PLANE LONGITUDE", -75.4);
    other.set("PLANE HEADING DEGREES TRUE", 225.0);
    if let Some([east, north]) = velocity {
        other.set("VELOCITY WORLD X", east);
        other.set("VELOCITY WORLD Z", north);
    }
    let mut session = begun();
    session.take(Aircraft::flying().frame());
    session.take(other.around([1, 1]));
    match session.take(Aircraft::flying().frame()) {
        News::Record(record) => record.traffic[0].track_deg,
        news => panic!("{news:?}"),
    }
}

#[test]
fn another_aircraft_goes_where_the_wind_takes_it_and_not_where_it_points() {
    let near = |velocity, expected: f64| {
        let track = track_of(Some(velocity)).unwrap();
        assert!((track - expected).abs() < 1e-6, "{track}");
    };
    near([100.0, 0.0], 90.0);
    near([0.0, -100.0], 180.0);
    near([-100.0, 0.0], 270.0);
    assert_eq!(track_of(Some([0.1, 0.1])), Some(225.0), "it stands");
    assert_eq!(track_of(None), Some(225.0), "nothing is told of its way");
}

/// The user's aircraft has a number of its own in what is told, and not the one it is asked
/// for with. If it is told of among those around, it is left out.
#[test]
fn the_users_aircraft_is_no_traffic() {
    let mut own = Aircraft::flying();
    own.set("PLANE LATITUDE", 39.13);
    own.set("PLANE LONGITUDE", -75.47);
    let mut session = begun();
    session.take(own.frame());
    session.take(own.around([1, 1]));
    let News::Record(record) = session.take(own.frame()) else {
        panic!("no record");
    };
    assert_eq!(record.traffic, []);
}

/// What is sent, by what it is about.
fn sent(session: &mut Session) -> Vec<String> {
    let orders = session.orders();
    orders.iter().map(|one| one.about().to_owned()).collect()
}

#[test]
fn the_servos_let_go_once_and_turn_the_rival_off() {
    let mut session = begun();
    session.orders();
    session.release_controls();
    assert!(
        session.orders().is_empty(),
        "they have nothing to let go of"
    );
    let held = Moved {
        yoke: Some([0.1, 0.3]),
        trims: Trims {
            aileron: 0.0,
            elevator_deg: 4.0,
        },
        free: None,
    };
    let mut aircraft = Aircraft::flying();
    session.take(aircraft.frame());
    session.move_controls(held);
    assert_eq!(sent(&mut session), ["the controls"]);
    aircraft.set("AUTOPILOT MASTER", 1.0);
    session.take(aircraft.frame());
    session.move_controls(held);
    assert_eq!(sent(&mut session), ["AUTOPILOT_OFF", "the controls"]);
    session.release_controls();
    let released = Moved {
        yoke: Some([0.0; 2]),
        ..held
    };
    assert_eq!(session.orders(), released.orders());
    session.release_controls();
    assert!(session.orders().is_empty());
}

#[test]
fn a_press_on_the_yoke_is_held_for_a_moment_of_the_flight() {
    let mut session = begun();
    let told = sent(&mut session);
    for name in ["AUTOPILOT_OFF", "ELEV_TRIM_UP", "ELEV_TRIM_DN"] {
        assert!(told.iter().filter(|one| *one == name).count() >= 2);
    }
    let mut aircraft = Aircraft::flying();
    let mut at = |session: &mut Session, clock_s: f64| {
        aircraft.set("SIMULATION TIME", clock_s);
        match session.take(aircraft.frame()) {
            News::Record(record) => record.yoke(),
            news => panic!("{news:?}"),
        }
    };
    let nothing = Yoke::default();
    assert_eq!(at(&mut session, 100.0), nothing);
    // The disconnect, by its three events, and by one that says not to.
    session.take(event(202, 0));
    assert_eq!(at(&mut session, 101.0), nothing);
    for (number, value) in [(201, 0), (202, 1), (203, 0)] {
        session.take(event(number, value));
        let held = at(&mut session, 102.0);
        assert!(held.disconnect && held.trim == 0, "{number}");
        assert!(at(&mut session, 102.2).disconnect);
        assert_eq!(at(&mut session, 103.0), nothing);
        at(&mut session, 101.0);
    }
    // Pressed again and again, while no frame comes for long.
    session.take(event(204, 1));
    assert_eq!(at(&mut session, 110.0).trim, 1);
    session.take(event(204, 1));
    assert_eq!(at(&mut session, 111.0).trim, 1);
    session.take(event(205, 1));
    assert_eq!(at(&mut session, 111.1).trim, -1);
    // Another flight begins.
    assert_eq!(at(&mut session, 3.0), nothing);
}

#[test]
fn the_button_for_a_go_around_is_held_for_a_moment_and_is_none_of_the_servos() {
    let mut session = begun();
    let told = sent(&mut session);
    let named = told.iter().filter(|one| *one == "AUTO_THROTTLE_TO_GA");
    assert_eq!(named.count(), 2, "named and listened to");
    let mut aircraft = Aircraft::flying();
    let mut at = |session: &mut Session, clock_s: f64| {
        aircraft.set("SIMULATION TIME", clock_s);
        match session.take(aircraft.frame()) {
            News::Record(record) => (record.goes_around(), record.yoke()),
            news => panic!("{news:?}"),
        }
    };
    let nothing = Yoke::default();
    assert_eq!(at(&mut session, 100.0), (false, nothing));
    session.take(event(206, 0));
    assert_eq!(at(&mut session, 101.0), (true, nothing));
    assert_eq!(at(&mut session, 101.2), (true, nothing));
    assert_eq!(at(&mut session, 102.0), (false, nothing));
}

#[test]
fn the_servos_move_with_the_simulators_signs_and_its_travel_of_the_trim() {
    let mut aircraft = Aircraft::flying();
    for name in ["PLANE PITCH DEGREES", "PLANE BANK DEGREES"] {
        aircraft.set(name, 0.0);
    }
    let record = aircraft.record();
    let mut servos = Servos::default();
    let yoke = Yoke::default();
    let sensed = sense(&record, servos.report(yoke), 1.0);
    let asked = ServoCommands {
        follow: Some(Commands {
            roll_deg: 15.0,
            pitch_deg: 5.0,
        }),
        ..ServoCommands::default()
    };
    let moved = servos
        .drive(&record, (&asked, yoke), &sensed, 0.02)
        .unwrap();
    let [aileron, elevator] = moved.yoke.unwrap();
    assert!(aileron > 0.02, "to the right: {moved:?}");
    assert!(elevator > -0.05, "nose up: {moved:?}");

    let none = ServoCommands::default();
    let idle = servos.drive(&record, (&none, yoke), &sensed, 0.02);
    assert_eq!(idle, None, "the pilot has them");
    let mut trimmed = |trim: i8| {
        let yoke = Yoke { trim, ..yoke };
        let moved = servos.drive(&record, (&none, yoke), &sensed, 0.5);
        let moved = moved.unwrap();
        assert_eq!(moved.yoke, None, "the pilot has them");
        moved.trims.elevator_deg
    };
    // Three hundredths of the travel, of which 20 degrees are above neutral.
    assert!((trimmed(1) - 3.6).abs() < 1e-9);
    assert!((trimmed(-1) - 2.4).abs() < 1e-9);
}

/// Bytes as the simulator sent them on 26 December 2026 for an aircraft over Lake Brienz: the
/// latitude, the longitude and the altitude, with no number before any of them. The
/// other values are left zero here.
#[test]
fn the_aircraft_around_come_without_numbers() {
    let heard = [
        0x4047_5b55_b796_95f5_u64,
        0x401f_e7f1_d49b_9a5d,
        0x40bb_3015_6333_8ecb,
    ];
    let mut values: Vec<u8> = heard.iter().flat_map(|bits| bits.to_le_bytes()).collect();
    values.resize(9 * 8 + Kind::Text.length(), 0);
    assert_eq!(values.len(), 104);
    let told = |count, values| {
        let mut session = begun();
        session.take(Aircraft::flying().frame());
        session.take(Message::Data(Data {
            request: 3,
            object: 541_000,
            entry: [1, 1],
            count,
            values,
        }));
        match session.take(Aircraft::flying().frame()) {
            News::Record(record) => record.traffic,
            news => panic!("{news:?}"),
        }
    };
    let [one] = told(10, values.clone()).try_into().unwrap();
    assert!((one.at.lat_deg - 46.7136).abs() < 1e-4, "{:?}", one.at);
    assert!((one.at.lon_deg - 7.9765).abs() < 1e-4, "{:?}", one.at);
    assert!((one.altitude_ft.unwrap() - 6_960.1).abs() < 0.1, "{one:?}");
    assert_eq!(told(9, values), [], "nobody knows which one is missing");
}

#[test]
fn a_clock_that_goes_on_without_frames_tells_of_a_flight_that_is_not_heard() {
    let mut aircraft = Aircraft::flying();
    let mut session = begun();
    let names = |aircraft: &Aircraft| aircraft.message(2, &List::names(), [1, 1]);
    session.take(names(&aircraft));
    assert!(!session.flies_on(), "no frame has come yet");
    session.take(aircraft.frame());
    session.take(names(&aircraft));
    assert!(!session.flies_on(), "it stands still");
    aircraft.set("SIMULATION TIME", 83.0);
    session.take(names(&aircraft));
    assert!(session.flies_on());
    session.take(aircraft.frame());
    assert!(!session.flies_on());
}
