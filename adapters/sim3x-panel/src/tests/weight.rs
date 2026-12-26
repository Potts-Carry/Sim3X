//! What a panel on another device costs the network.

use std::net::{Shutdown, TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use sim_glass_link::{Host, Station};
use sim3x_avionics::demo::{FIELD, Flier};
use sim3x_avionics::sensed::{Metar, RadarLoop, Weather, WeatherGrid};

use crate::{CrewAction, PROTOCOL, Published, Received, Survey};

const PATIENCE: Duration = Duration::from_secs(20);

/// Passes on what the host at the far end of it sends, and counts the bytes.
fn counted(host: std::net::SocketAddr) -> (std::net::SocketAddr, Arc<AtomicU64>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let (address, count) = (listener.local_addr().unwrap(), Arc::new(AtomicU64::new(0)));
    let counting = Arc::clone(&count);
    std::thread::spawn(move || {
        let (mut near, _) = listener.accept().unwrap();
        let mut far = TcpStream::connect(host).unwrap();
        let (mut back, mut to) = (near.try_clone().unwrap(), far.try_clone().unwrap());
        std::thread::spawn(move || std::io::copy(&mut back, &mut to));
        let mut some = vec![0; 1 << 16];
        while let Ok(long @ 1..) = std::io::Read::read(&mut far, &mut some) {
            counting.fetch_add(long as u64, Ordering::SeqCst);
            if std::io::Write::write_all(&mut near, &some[..long]).is_err() {
                break;
            }
        }
        near.shutdown(Shutdown::Both).ok();
    });
    (address, count)
}

/// More weather than a receiver holds.
fn stormy() -> Weather {
    let picture = |age_min: f64| WeatherGrid {
        columns: 400,
        levels: (0..160_000_u32).map(|n| (n % 977 / 170) as u8).collect(),
        age_min,
        ..WeatherGrid::default()
    };
    let radar = || RadarLoop {
        newest: Some(picture(2.0)),
        before: vec![picture(20.0), picture(40.0)],
    };
    let report = |n: u32| Metar {
        ident: format!("K{n:04}"),
        at: FIELD,
        text: format!("K{n:04} 231751Z 33012KT 10SM FEW250 04/M06 A3012 RMK AO2 SLP204"),
        ceiling_ft: None,
        visibility_sm: Some(10.0),
        wind_deg: Some(330.0),
        wind_kt: 12.0,
        gust_kt: None,
        altimeter_inhg: Some(30.12),
        temperature_c: Some(4.0),
        dewpoint_c: Some(-6.0),
        age_min: f64::from(n % 60),
    };
    Weather {
        regional: radar(),
        national: radar(),
        metars: (0..2_000).map(report).collect(),
        ..Weather::default()
    }
}

#[test]
fn what_stands_still_is_sent_once() {
    let own = "127.0.0.1:0".parse().unwrap();
    let host = Host::<CrewAction>::listen(own, "test", PROTOCOL).unwrap();
    let (address, count) = counted(host.address());
    let station: Station<Received, CrewAction> =
        Station::connect_blocking(address, PROTOCOL, PATIENCE).unwrap();
    assert!(host.next_blocking(PATIENCE).is_some());
    let mut flier = Flier::touring();
    let mut survey = Survey::default();
    flier.weather = Some(stormy());
    let sent = [(); 60].map(|()| {
        flier.fly(0.05);
        survey.go_on(FIELD, |at| Some(at.lat_deg * 100.0));
        let (suite, ground) = (&flier.suite, survey.ground());
        let published = Published {
            suite,
            ground,
            pictures: 0,
        };
        host.publish(&published).unwrap();
        let received = station.latest_blocking(PATIENCE).unwrap();
        assert_eq!(*received.suite, flier.suite);
        assert_eq!(&received.ground, ground);
        count.swap(0, Ordering::SeqCst)
    });
    let [first, later @ ..] = &sent;
    assert!(*first > 1_000_000, "{first}");
    let mean = later.iter().sum::<u64>() / later.len() as u64;
    assert!(mean < 6_000, "{mean} of {first} bytes");
}
