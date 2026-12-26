use super::*;

const COM: Side = Side::Com;

fn hold(bench: &mut Bench, for_s: f64) {
    bench.down(Key::VolumeKnob);
    bench.wait(for_s);
}

// NCM-012, NCM-014, NCM-015
#[test]
fn the_volume_knob_held_for_two_seconds_tunes_the_emergency_frequency() {
    let mut bench = Bench::new();
    hold(&mut bench, 1.75);
    assert_eq!(bench.view().knobs.volume[0], "Hold for 121.50");
    assert_eq!(bench.khz(COM), [118_000, 124_850]);
    bench.wait(0.25);
    assert_eq!(bench.khz(COM), [121_500, 118_000]);
    bench.wait(10.0);
    bench.up(Key::VolumeKnob).unwrap();
    assert_eq!(bench.khz(COM), [121_500, 118_000]);
    assert!(!bench.window().has_open_squelch);
    hold(&mut bench, 3.0);
    assert_eq!(bench.khz(COM), [121_500, 118_000]);
}

// NCM-013
#[test]
fn it_works_without_position_or_picture_on_any_page_and_with_the_receiver_selected() {
    let mut bench = Bench::starting(memory(), None);
    bench.inputs.satellites = Satellites::NONE;
    bench.inputs.faults.picture = true;
    bench.press(Key::SmallKnob).unwrap();
    hold(&mut bench, 2.0);
    assert_eq!(bench.khz(COM), [121_500, 118_000]);
}

// NFL-013, NFL-012
#[test]
fn a_stuck_volume_knob_tunes_it_once_and_turning_goes_on_working() {
    let mut bench = Bench::new();
    hold(&mut bench, 40.0);
    assert_eq!(bench.khz(COM), [121_500, 118_000]);
    assert_eq!(bench.messages(), [Message::VolumeKnobStuck]);
    bench.turn(Knob::Volume, 1).unwrap();
    assert_eq!(bench.window().volume, Some(55));
}

// NFL-011
#[test]
fn a_stuck_small_knob_goes_on_tuning() {
    let mut bench = Bench::new();
    bench.down(Key::SmallKnob);
    bench.wait(31.0);
    let [active, standby] = bench.khz(COM);
    bench.turn(Knob::Large, 1).unwrap();
    assert_eq!(bench.khz(COM), [active, standby + 1_000]);
}

// NCM-016, NFL-002, NFL-004
#[test]
fn a_radio_that_loses_the_rest_of_the_unit_goes_to_the_emergency_frequency() {
    let mut bench = Bench::new();
    bench.touch(Touch::StandbyWindow).unwrap();
    bench.touch(Touch::Find).unwrap();
    bench.inputs.faults.com.is_silent = true;
    bench.wait(STEP_S);
    assert_eq!(bench.unit.com_tuned(), Some(com(121_500)));
    assert!(bench.is_home() && bench.window().is_failed);
    assert_eq!(bench.window().frequencies.active.to_string(), "118.00");
    for touch in [Touch::StandbyWindow, Touch::ActiveWindow] {
        assert_eq!(bench.touch(touch), Err(Refused::UnitFailed));
    }
    assert_eq!(bench.turn(Knob::Large, 1), Err(Refused::UnitFailed));
    hold(&mut bench, 3.0);
    assert_eq!(bench.khz(COM), [118_000, 124_850]);
    bench.inputs.faults.com.is_silent = false;
    bench.wait(STEP_S);
    assert_eq!(bench.unit.com_tuned(), Some(com(118_000)));
}

// NFL-020, NCM-016
#[test]
fn the_radio_for_speech_has_a_supply_of_its_own() {
    let mut bench = Bench::new();
    bench.inputs.is_com_fed = false;
    bench.inputs.talks = true;
    bench.wait(STEP_S);
    assert_eq!(bench.unit.com_tuned(), None);
    assert_eq!(bench.unit.transmission(), None);
    assert_eq!(bench.unit.com_sound(), None);
    assert!(bench.window().is_failed);
    assert!(bench.unit.nav_tuned().is_some() && bench.unit.position().is_some());
    bench.inputs.is_com_fed = true;
    bench.inputs.is_fed = false;
    bench.wait(STEP_S);
    assert_eq!(bench.unit.state(), None);
    assert_eq!(bench.unit.nav_tuned(), None);
    assert_eq!(bench.unit.com_tuned(), Some(com(121_500)));
    let sent = bench.unit.transmission().map(|sent| sent.channel);
    assert_eq!(sent, Some(com(121_500)));
    bench.wait(30.0);
    assert_eq!(bench.unit.transmission(), None);
}
