use super::*;

/// A unit on which everything that is kept was changed at its own controls.
fn worked() -> Bench {
    let mut bench = Bench::new();
    bench.act(Action::Outer(1)).unwrap();
    bench.act(Action::Small(-20)).unwrap();
    bench.press(Key::DoubleKnob).unwrap();
    bench.act(Action::Inner(1)).unwrap();
    bench.press(Key::Transfer).unwrap();
    bench.press(Key::Menu).unwrap();
    bench.act(Action::Inner(2)).unwrap();
    bench.press(Key::DoubleKnob).unwrap();
    bench.act(Action::Inner(3)).unwrap();
    bench.press(Key::DoubleKnob).unwrap();
    bench
}

// RME-001, RME-006, RME-008, RME-013, RME-015
#[test]
fn what_was_set_is_there_again_after_a_loss_of_supply_and_in_the_next_flight() {
    let mut bench = worked();
    let memory = bench.radio.memory();
    assert_eq!(bench.com(), [119_100, 122_900]);
    assert_eq!(bench.nav(), [115_450, 117_400]);
    assert_eq!(memory.com.volume, Volume::new(0.3).unwrap());
    assert_eq!(memory.nav.volume, Volume::new(0.4).unwrap());
    assert_eq!(
        (memory.vor_info, memory.function),
        (VorInfo::From, Function::Timer)
    );
    bench.lose_supply(10.0);
    assert_eq!(bench.radio.memory(), memory);
    let next = Bench::of(memory, Setup::default());
    assert_eq!(next.radio.memory(), memory);
    assert_eq!(next.radio.state(), bench.radio.state());
}

// RME-009, RME-010
#[test]
fn after_a_start_the_squelch_is_automatic_and_the_monitoring_off() {
    let mut bench = Bench::new();
    bench.press(Key::SmallKnob).unwrap();
    bench.press(Key::Monitor).unwrap();
    let com = |bench: &Bench| {
        let com = bench.radio.state().unwrap().com;
        (com.squelch_open, com.monitoring)
    };
    assert_eq!(com(&bench), (true, true));
    bench.lose_supply(1.0);
    assert_eq!(com(&bench), (false, false));
}

#[test]
fn an_open_page_is_gone_after_a_start_and_the_knob_is_with_speech() {
    let mut bench = Bench::new();
    bench.press(Key::DoubleKnob).unwrap();
    bench.press(Key::Menu).unwrap();
    bench.lose_supply(1.0);
    assert_eq!(bench.page(), None);
    assert_eq!(bench.view().com.standby.look, Look::Framed);
}
