//! What goes wrong between the two, and that the pilot always gets the controls back.

use std::sync::atomic::AtomicBool;

use super::*;

/// Lets X-Plane go on with its frames, on its own clock, until `is` so.
fn run_until(xplane: &mut StandIn, is: impl Fn(&StandIn) -> bool) {
    let began = Instant::now();
    while began.elapsed() < PATIENCE {
        xplane.take();
        if is(xplane) {
            return;
        }
        xplane.fly(0.01);
        xplane.send();
        std::thread::sleep(Duration::from_millis(10));
    }
    panic!("that never was: {xplane:?}")
}

/// X-Plane goes on with its frames while the host says goodbye.
#[test]
fn told_to_stop_it_takes_the_servos_off_and_asks_for_nothing_more() {
    let mut together = Together::engaged();
    let host = together.host.take().unwrap();
    let running = std::thread::Builder::new()
        .name("xplane host".to_owned())
        .spawn(move || host.run_blocking(&AtomicBool::new(true)))
        .unwrap();
    run_until(&mut together.xplane, |xplane| !xplane.is_asked());
    running.join().unwrap().unwrap();
    assert_eq!(together.servos(), [0.0; 3]);
}

/// All its requests are ended by then, and one after the other: X-Plane has to read them
/// meanwhile, since they do not all fit where they wait for it.
#[test]
fn a_host_that_ends_in_any_other_way_takes_them_off_too() {
    let mut together = Together::engaged();
    let host = together.host.take();
    let ending = std::thread::Builder::new()
        .name("xplane host".to_owned())
        .spawn(move || drop(host))
        .unwrap();
    run_until(&mut together.xplane, |xplane| !xplane.is_asked());
    ending.join().unwrap();
    assert_eq!(together.servos(), [0.0; 3]);
}

#[test]
fn started_after_one_that_was_killed_it_takes_the_servos_off_first() {
    let mut together = Together::engaged();
    // It does nothing any more until the test is over, as if the system had ended it.
    let _killed = together.host.take();
    together.xplane.take();
    assert_eq!(together.servos()[0], 1.0, "they stay in X-Plane");
    together.start_host();
    together.listen();
    together.turn();
    assert_eq!(together.servos(), [0.0; 3]);
    // Afterwards another program may have them.
    together.fly(0.5);
    together.xplane.set(OVERRIDE, 1.0);
    together.fly(0.5);
    assert_eq!(together.servos()[0], 1.0);
}

#[test]
fn a_release_that_was_lost_is_sent_again() {
    let mut together = Together::engaged();
    together.disconnect();
    // X-Plane still tells of the servos in the next record.
    together.xplane.set(OVERRIDE, 1.0);
    together.fly(2.0 * FRAME_S);
    assert_eq!(together.servos(), [0.0; 3]);
}

/// X-Plane 12.4.4 drew no frame for 2.3 seconds on a busy computer, and its clock stood still.
#[test]
fn an_xplane_that_stutters_does_not_cost_the_autopilot() {
    let mut together = Together::engaged();
    for _ in 0..23 {
        together.stand_still();
    }
    assert!(together.suite().sensed.attitude.is_some());
    together.fly(1.0);
    assert!(together.suite().afcs.engaged);
    assert_eq!(together.servos()[0], 1.0);
}

/// Beside X-Plane 12.4.4 on a busy computer frames came up to 0.6 seconds late, many times in
/// a flight.
#[test]
fn the_servos_keep_the_controls_through_a_late_frame() {
    let mut together = Together::engaged();
    for tenths in 1..=6 {
        together.stand_still();
        assert_eq!(together.servos()[0], 1.0, "after {tenths} tenths");
    }
}

/// X-Plane 12.4.4 drew no frame for 6.2 seconds as another weather was set in flight.
#[test]
fn an_xplane_that_loads_does_not_cost_the_autopilot() {
    let mut together = Together::engaged();
    for _ in 0..62 {
        together.stand_still();
        assert!(together.suite().sensed.attitude.is_some());
    }
    together.fly(1.0);
    assert!(together.suite().afcs.engaged);
    assert_eq!(together.servos()[0], 1.0);
}

/// Only Windows tells a program that nobody took its datagram.
#[cfg(windows)]
#[test]
fn an_xplane_that_was_closed_is_not_waited_for() {
    let mut together = Together::engaged();
    for _ in 0..20 {
        together.stand_still();
    }
    assert!(together.suite().sensed.attitude.is_some());
    drop(std::mem::replace(&mut together.xplane, StandIn::start()));
    for _ in 0..20 {
        together.stand_still();
    }
    assert!(together.suite().sensed.attitude.is_none());
    assert!(!together.suite().afcs.engaged);
}

/// It flies on, and nobody would hear of it.
#[test]
fn an_xplane_that_has_forgotten_who_asked_is_told_again() {
    let mut together = Together::engaged();
    together.xplane.forget();
    let began = Instant::now();
    let heard = |together: &mut Together| {
        together.now += Duration::from_millis(100);
        together.xplane.fly(0.1);
        together.turn() != Stepped::Alone
    };
    let first = together.now;
    while !heard(&mut together) {
        assert!(began.elapsed() < PATIENCE, "it was never told");
    }
    assert!(together.now - first < Duration::from_secs(4));
    together.fly(1.0);
    assert!(together.suite().afcs.engaged);
}

#[test]
fn an_xplane_that_hangs_is_told_from_one_that_loads() {
    let mut together = Together::engaged();
    for _ in 0..199 {
        together.stand_still();
    }
    assert!(together.suite().sensed.attitude.is_some());
    for _ in 0..20 {
        together.stand_still();
    }
    assert!(together.suite().sensed.attitude.is_none());
    together.now += Duration::from_secs(3);
    together.turn_alone();
    assert!(!together.suite().afcs.engaged);
}

/// As the README has it.
#[test]
fn the_servos_let_go_first_then_the_sensors_fail_and_at_last_the_position_is_gone() {
    let mut together = Together::engaged();
    let mut silent = |tenths: u32| {
        for _ in 0..tenths {
            together.stand_still();
        }
        let sensed = &together.suite().sensed;
        let (attitude, gps) = (sensed.attitude.is_some(), sensed.gps.is_some());
        (together.servos()[0] == 1.0, attitude, gps)
    };
    assert_eq!(silent(6), (true, true, true), "0.6 s");
    assert_eq!(silent(3), (false, true, true), "0.9 s");
    assert_eq!(silent(198), (false, true, true), "20.7 s");
    assert_eq!(silent(6), (false, false, true), "21.3 s");
    assert_eq!(silent(10), (false, false, false), "22.3 s");
}

#[test]
fn an_xplane_that_is_started_again_is_asked_again() {
    let mut together = Together::engaged();
    together.xplane.start_again();
    together.now += Duration::from_secs(3);
    together.listen();
    together.fly(1.0);
    assert!(!together.suite().afcs.engaged, "it is another flight");
    assert_eq!(together.servos(), [0.0; 3]);
    assert!(together.suite().sensed.attitude.is_some());
}

#[test]
fn requests_that_were_lost_are_sent_again() {
    let mut together = Together::new();
    together.xplane.loses = 25;
    together.listen();
    assert_eq!(together.xplane.loses, 0);
    let sensed = &together.suite().sensed;
    assert!(sensed.air.is_some() && sensed.gps.is_some());
}

#[test]
fn started_in_a_pause_it_shows_where_the_aircraft_is() {
    let mut together = Together::new();
    together.xplane.set("sim/time/paused", 1.0);
    together.listen();
    assert!(together.suite().sensed.gps.is_some());
    assert_eq!(together.servos(), [0.0; 3]);
}

/// X-Plane's attitude stands still without power, and looks sound.
#[test]
fn the_servos_are_off_in_the_frame_in_which_the_power_goes() {
    let mut together = Together::engaged();
    together.xplane.volts = [0.0; 2];
    together.fly(FRAME_S);
    assert_eq!(together.servos(), [0.0; 3]);
    together.fly(1.0);
    assert!(!together.suite().status.display.is_on());
    together.xplane.volts = [24.0; 2];
    together.fly(1.0);
    assert!(together.suite().status.display.is_on());
    assert!(!together.suite().afcs.engaged);
    assert!(together.suite().status.aligning);
    assert_eq!(together.servos(), [0.0; 3]);
}

/// Either bus feeds the screen in X-Plane's cockpit too.
#[test]
fn a_bus_that_fails_alone_costs_nothing() {
    for (volts, shown) in [([0.0, 24.5], 24.5), ([28.0, 0.0], 28.0)] {
        let mut together = Together::engaged();
        together.xplane.volts = volts;
        together.fly(2.0);
        let suite = together.suite();
        assert!(
            suite.status.display.is_on() && suite.afcs.engaged,
            "{volts:?}"
        );
        assert_eq!(suite.sensed.engine.volts, Some(shown));
        assert_eq!(together.servos()[0], 1.0, "{volts:?}");
        together.xplane.volts = [0.0; 2];
        together.fly(FRAME_S);
        assert_eq!(together.servos(), [0.0; 3], "{volts:?}");
    }
}
