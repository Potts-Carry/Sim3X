//! What goes wrong between the two, and that the pilot always gets the controls back.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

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

#[test]
fn told_to_stop_it_takes_the_servos_off_and_asks_for_nothing_more() {
    let mut together = Together::engaged();
    let host = together.host.take().unwrap();
    let stop = Arc::new(AtomicBool::new(false));
    let running = {
        let stop = Arc::clone(&stop);
        let run = move || host.run_blocking(&stop);
        std::thread::Builder::new()
            .name("xplane host".to_owned())
            .spawn(run)
            .unwrap()
    };
    let until_s = together.xplane.clock_s + 1.0;
    run_until(&mut together.xplane, |xplane| xplane.clock_s > until_s);
    assert_eq!(together.servos()[0], 1.0, "it flies on");
    stop.store(true, Ordering::SeqCst);
    run_until(&mut together.xplane, |xplane| !xplane.is_asked());
    running.join().unwrap().unwrap();
    assert_eq!(together.servos(), [0.0; 3]);
}

#[test]
fn a_host_that_ends_in_any_other_way_takes_them_off_too() {
    let mut together = Together::engaged();
    drop(together.host.take());
    together.xplane.take();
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
    let began = Instant::now();
    let now = together.now;
    while began.elapsed() < Duration::from_millis(2_300) {
        together.now = now + began.elapsed();
        together.turn_alone();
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
    let began = Instant::now();
    let now = together.now;
    while began.elapsed() < Duration::from_millis(600) {
        together.now = now + began.elapsed();
        together.turn_alone();
        assert_eq!(together.servos()[0], 1.0, "{:?}", began.elapsed());
    }
}

#[test]
fn an_xplane_that_is_gone_is_told_from_one_that_stutters() {
    let mut together = Together::engaged();
    let began = Instant::now();
    let now = together.now;
    while together.suite().sensed.attitude.is_some() {
        assert!(began.elapsed() < PATIENCE, "nobody was told");
        together.now = now + began.elapsed();
        together.turn_alone();
    }
    assert!(began.elapsed() > Duration::from_secs(5));
    together.now += Duration::from_secs(3);
    together.turn_alone();
    assert!(!together.suite().afcs.engaged);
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
