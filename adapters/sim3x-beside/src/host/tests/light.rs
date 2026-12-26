//! The light in the cockpit.

use super::*;

#[test]
fn the_photocell_feels_the_day_and_the_night_and_not_that_the_simulator_is_silent() {
    let mut bench = Bench::new();
    let lux = |bench: &Bench| bench.host.suite().sensed.cockpit_lux.unwrap();
    // Noon and midnight of the 21st of June 2026 where it flies.
    bench.sensed.utc_s = Some(1_782_061_200.0);
    bench.fly(1.0);
    assert!(lux(&bench) > 5_000.0, "{}", lux(&bench));
    bench.sensed.utc_s = Some(1_782_018_000.0);
    bench.fly(1.0);
    let dark = lux(&bench);
    assert!(dark < 0.01, "{dark}");
    for _ in 0..200 {
        bench.hear(Heard::Nothing);
    }
    let suite = bench.host.suite();
    assert!(suite.sensed.attitude.is_none(), "nothing came for long");
    assert_eq!(suite.sensed.cockpit_lux, Some(dark));
}

#[test]
fn the_dimmer_stays_where_it_was_while_the_simulator_is_silent() {
    let mut bench = Bench::new();
    bench.sensed.light_bus = Some(0.3);
    bench.fly(1.0);
    assert_eq!(bench.host.suite().sensed.light_bus, Some(0.3));
    for _ in 0..200 {
        bench.hear(Heard::Nothing);
    }
    let sensed = &bench.host.suite().sensed;
    assert!(sensed.attitude.is_none(), "nothing came for long");
    assert_eq!(sensed.light_bus, Some(0.3));
}
