//! A flight without a window, for a tablet to be linked to by hand, which needs
//! `SIMULATE_GLASS_LINK=0.0.0.0:46420`.

use std::time::{Duration, Instant};

use super::*;

const STEP: Duration = Duration::from_millis(20);

#[test]
#[ignore = "flies in real time for $SIMULATE_GLASS_FLIGHT_S seconds for a tablet to show"]
fn a_flight_for_a_tablet() {
    let seconds = std::env::var("SIMULATE_GLASS_FLIGHT_S")
        .ok()
        .and_then(|seconds| seconds.parse().ok())
        .unwrap_or(60);
    let mut options = Options::given([], |name| std::env::var_os(name)).unwrap();
    options.keeps = crate::Keeps::Nothing;
    options.volume = 0.0;
    let mut bench = n642sp(options);
    let began = Instant::now();
    let mut next = began;
    let mut on_course = false;
    while began.elapsed() < Duration::from_secs(seconds) {
        bench
            .fly(STEP.as_secs_f64(), STEP.as_secs_f64(), CRUISE)
            .unwrap();
        if !on_course && began.elapsed() > Duration::from_secs(1) {
            on_course = true;
            fly_up_the_bay(deck_mut(&mut bench));
        }
        next += STEP;
        std::thread::sleep(next.saturating_duration_since(Instant::now()));
    }
}
