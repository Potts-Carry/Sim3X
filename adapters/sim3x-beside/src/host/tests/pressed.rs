//! Buttons of the yoke at a panel that are pressed and let go between two records.

use super::*;

const NOSE_UP: Yoke = Yoke {
    disconnect: false,
    trim: 1,
};
const FREE: Yoke = Yoke {
    disconnect: false,
    trim: 0,
};

impl Bench {
    fn tap(&mut self, yoke: Yoke) {
        for held in [yoke, FREE] {
            self.host.deck.work(CrewAction::Hold(held));
        }
    }

    fn servos(&self) -> [bool; 2] {
        let servos = self.host.suite().sensed.servos;
        [servos.trim_switch, servos.disconnect_held]
    }
}

/// The simulator took longer over a frame than the pilot over the switch.
#[test]
fn a_tap_between_two_records_counts_for_one() {
    let mut bench = Bench::engaged();
    bench.tap(NOSE_UP);
    // The frame is only late.
    bench.hear(Heard::Nothing);
    bench.fly(FRAME.as_secs_f64());
    assert_eq!(bench.servos(), [true, false]);
    assert!(!bench.host.suite().afcs.engaged, "the tap was lost");
    bench.fly(FRAME.as_secs_f64());
    assert_eq!(bench.servos(), [false; 2], "it is free again");
}

#[test]
fn a_tap_on_the_disconnect_reaches_the_servos_too() {
    let mut bench = Bench::engaged();
    bench.tap(Yoke {
        disconnect: true,
        ..FREE
    });
    bench.fly(FRAME.as_secs_f64());
    assert_eq!(bench.servos(), [false, true]);
    assert!(!bench.host.suite().afcs.engaged);
}

#[test]
fn a_switch_that_stays_held_counts_until_it_is_let_go() {
    let mut bench = Bench::new();
    bench.host.deck.work(CrewAction::Hold(NOSE_UP));
    for _ in 0..3 {
        bench.fly(FRAME.as_secs_f64());
        assert_eq!(bench.servos(), [true, false]);
    }
    bench.host.deck.work(CrewAction::Hold(FREE));
    bench.fly(FRAME.as_secs_f64());
    assert_eq!(bench.servos(), [false; 2]);
}

/// What was done while the simulator was gone is not done to it when it is back.
#[test]
fn a_tap_during_a_silence_is_forgotten() {
    let mut bench = Bench::new();
    bench.fly(1.0);
    for _ in 0..50 {
        bench.hear(Heard::Nothing);
    }
    bench.tap(NOSE_UP);
    bench.hear(Heard::Nothing);
    bench.fly(FRAME.as_secs_f64());
    assert_eq!(bench.servos(), [false; 2]);
}
