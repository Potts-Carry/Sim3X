//! X-Plane's air, told to a program that asks for it.

use std::ffi::c_int;
use std::net::{Ipv4Addr, SocketAddr};
use std::time::{Duration, Instant};

use sim_air_link::{Answer, Asker, Cloud, Point, Teller, Wind};

use super::{XPlane, until};

const POINT: Point = Point {
    latitude_deg: 12.5,
    longitude_deg: -75.0,
    altitude_m: 30.0,
};

/// Finds a port that is free, for the plugin to wait at.
pub(super) fn free() -> SocketAddr {
    let teller = Teller::open(0).unwrap();
    let address = teller.address().unwrap();
    assert_eq!(address.ip(), Ipv4Addr::LOCALHOST);
    address
}

/// Has X-Plane be of a kind, and tells how often it was asked.
fn weather(xplane: &XPlane, kind: c_int) -> u32 {
    call!(xplane.xplm, b"stand_in_weather", (c_int) -> u32, kind)
}

/// Asks until there is an answer, with a frame drawn between two looks.
fn answered(xplane: &XPlane, asker: &mut Asker) -> Answer {
    let number = asker.ask(&POINT);
    let mut found = None;
    until("the air", || {
        xplane.frame();
        found = asker.answer().filter(|answer| answer.number == number);
        found.is_some()
    });
    found.unwrap()
}

/// The plugin is not enabled before this, nor after it.
pub(super) fn told(xplane: &XPlane, address: SocketAddr) {
    let mut asker = Asker::open(address).unwrap();
    let before = weather(xplane, 1);
    xplane.enable();
    let air = answered(xplane, &mut asker).air.unwrap();
    assert!(air.is_reported);
    assert_eq!((air.temperature_c, air.dewpoint_c), (12.5, 5.0));
    assert_eq!((air.pressure_pa, air.sea_level_pa), (99_000.0, 101_000.0));
    assert_eq!((air.wind_from_deg, air.wind_m_s), (250.0, 9.0));
    assert_eq!((air.visibility_m, air.turbulence), (7_000.0, 0.5));
    let rain = (air.precipitation, air.precipitation_at_ground);
    assert_eq!(rain, (0.25, 0.75));
    let wind = Wind {
        altitude_m: 30.0,
        from_deg: 250.0,
        speed_m_s: 9.0,
        gust_m_s: 14.0,
        turbulence: 0.5,
    };
    assert_eq!(air.winds[0], Some(wind));
    assert!(air.winds.iter().skip(1).all(Option::is_none));
    let cloud = Cloud {
        kind: 2.0,
        cover: 0.5,
        base_m: 1_000.0,
        top_m: 2_000.0,
    };
    assert_eq!(air.clouds, [Some(cloud), None, None]);
    assert_eq!(weather(xplane, 1), before + 1);

    limited(xplane, &mut asker);

    // Zeros are no weather. The questions that were left are gone with the plugin.
    xplane.disable();
    weather(xplane, 2);
    xplane.enable();
    assert_eq!(answered(xplane, &mut asker).air, None);
    xplane.disable();
    let log = xplane.log();
    assert!(log.contains("asked for the weather"), "{log}");

    // Without the function the plugin does all the rest.
    let asked = weather(xplane, 0);
    xplane.enable();
    asker.ask(&POINT);
    for _ in 0..50 {
        xplane.frame();
    }
    assert_eq!((asker.answer(), weather(xplane, 0)), (None, asked));
    assert!(xplane.log().contains("does not tell a plugin"));
    xplane.disable();
    weather(xplane, 1);
    assert_eq!(xplane.left(), (0, 0), "{}", xplane.log());
}

/// However many questions there are and however fast the frames, X-Plane is asked ten times a
/// second.
fn limited(xplane: &XPlane, asker: &mut Asker) {
    for _ in 0..60 {
        asker.ask(&POINT);
    }
    let before = weather(xplane, 1);
    let start = Instant::now();
    while start.elapsed() < Duration::from_millis(500) {
        xplane.frame();
    }
    let most = start.elapsed().as_millis() / 100 + 1;
    let asked = u128::from(weather(xplane, 1) - before);
    assert!((1..=most).contains(&asked), "{asked} of {most}");
}
