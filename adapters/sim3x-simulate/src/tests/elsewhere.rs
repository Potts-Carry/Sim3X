//! The panel on another device.

use std::net::{Ipv4Addr, SocketAddr};
use std::time::Duration;

use sim_glass_link::Station;
use sim3x_avionics::sensed::Yoke;
use sim3x_panel::{CrewAction, PROTOCOL, Received};

use super::*;

const PATIENCE: Duration = Duration::from_secs(20);

struct Beside {
    bench: Bench,
    station: Station<Received, CrewAction>,
}

/// N642SP, which listens on a port of its own.
fn listening() -> Bench {
    n642sp(Options {
        link: Some(SocketAddr::new(Ipv4Addr::LOCALHOST.into(), 0)),
        ..Options::default()
    })
}

impl Beside {
    fn new() -> Self {
        let mut bench = listening();
        bench.attend();
        let address = panel(&mut bench).address().unwrap();
        let station = Station::connect_blocking(address, PROTOCOL, PATIENCE).unwrap();
        Self { bench, station }
    }

    /// Flies until the device shows avionics that are `as_wanted`.
    fn until(&mut self, as_wanted: impl Fn(&Received) -> bool) -> Received {
        for _ in 0..2_000 {
            self.bench.fly(0.02, 0.02, CRUISE).unwrap();
            let shown = self.station.latest_blocking(Duration::from_millis(5));
            if let Some(shown) = shown.filter(&as_wanted) {
                return shown;
            }
            assert!(self.station.ended().is_none());
        }
        panic!("the device never showed that");
    }
}

#[test]
fn it_shows_the_avionics_and_its_crew_works_them() {
    let mut beside = Beside::new();
    let shown = beside.until(|shown| shown.suite.sensed.gps.is_some());
    assert_eq!(shown.suite.aircraft.registration, "N642SP");
    let turn = Command::Select(Select::TurnHeading(10));
    let before = shown.suite.selections.heading_deg;
    beside.station.send(&CrewAction::Command(turn)).unwrap();
    let after = beside.until(|shown| shown.suite.selections.heading_deg != before);
    let turned = (after.suite.selections.heading_deg - before).rem_euclid(360.0);
    assert!((turned - 10.0).abs() < 1e-6, "{turned}");
    assert_eq!(
        suite(&beside.bench).selections.heading_deg,
        after.suite.selections.heading_deg
    );
    let held = Yoke {
        disconnect: true,
        trim: 0,
    };
    beside.station.send(&CrewAction::Hold(held)).unwrap();
    beside.until(|shown| shown.suite.sensed.servos.disconnect_held);
    assert_eq!(deck(&beside.bench).unwrap().yoke(), held);
}

#[test]
fn it_is_on_the_network_only_while_such_an_aircraft_is_flown() {
    let mut bench = listening();
    fly(&mut bench, 0.1);
    let address = panel(&mut bench).address().unwrap();
    bench.wear("n172sp").unwrap();
    fly(&mut bench, 0.1);
    let gone = Station::<Received, CrewAction>::connect_blocking(
        address,
        PROTOCOL,
        Duration::from_secs(1),
    );
    assert!(gone.is_err(), "nobody listens for an aircraft with dials");
    bench.wear("n642sp").unwrap();
    fly(&mut bench, 0.1);
    assert!(panel(&mut bench).address().is_some());
}
