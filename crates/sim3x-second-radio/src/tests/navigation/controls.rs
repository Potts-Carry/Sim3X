extern crate std;

use std::string::ToString;
use std::vec::Vec;

use super::*;

fn percent(bench: &Bench) -> u8 {
    match bench.nav_view().lower {
        Lower::Volume(volume) => {
            assert_eq!(volume.name, "NAV VOL");
            volume.percent.get()
        }
        other => panic!("{other:?}"),
    }
}

// RNV-001
#[test]
fn the_soft_key_opens_the_volume_with_either_radio_in_use() {
    let mut speech = Bench::new();
    open_volume(&mut speech);
    let mut navigation = Bench::new();
    select(&mut navigation);
    open_volume(&mut navigation);
    assert_eq!([percent(&speech), percent(&navigation)], [40, 40]);
}

// RNV-002, RNV-003
#[test]
fn the_outer_knob_changes_the_volume_by_ten_and_the_inner_one_by_one() {
    let mut bench = Bench::new();
    open_volume(&mut bench);
    let turned = [
        (Action::Outer(2), 60),
        (Action::Inner(-3), 57),
        (Action::Outer(i32::MAX), 100),
        (Action::Inner(1), 100),
        (Action::Outer(-11), 0),
        (Action::Inner(4), 4),
    ];
    for (action, expected) in turned {
        bench.act(action).unwrap();
        assert_eq!(percent(&bench), expected, "{action:?}");
    }
    assert_eq!(state(&bench).volume, Volume::new(0.04).unwrap());
    assert_eq!(bench.radio.memory().com.volume, kept().com.volume);
}

// RNV-004, RNV-005, RNV-006, RKN-015
#[test]
fn a_push_on_the_volume_lets_the_morse_code_be_heard_and_another_one_ends_it() {
    let mut bench = receiving(range(117_400, 10.0), VorInfo::Off);
    let heard = |bench: &Bench| bench.radio.nav_sound().unwrap().ident;
    open_volume(&mut bench);
    assert_eq!((bench.nav_view().ident_sign, heard(&bench)), (None, None));
    bench.press(Key::DoubleKnob).unwrap();
    let sign = bench.nav_view().ident_sign.unwrap();
    assert_eq!(
        (sign.letters, sign.ink, sign.is_struck),
        ("ID", Ink::Green, false)
    );
    assert_eq!(heard(&bench), Some(ident("UBG")));
    assert!(state(&bench).ident_audible);
    assert_eq!(bench.radio.nav_sound().unwrap().volume, kept().nav.volume);
    bench.press(Key::DoubleKnob).unwrap();
    assert_eq!((bench.nav_view().ident_sign, heard(&bench)), (None, None));
    assert!(!state(&bench).ident_audible);
    // Nobody hears it while the standby is listened to either (RNV-020).
    bench.press(Key::DoubleKnob).unwrap();
    bench.press(Key::Monitor).unwrap();
    assert_eq!((state(&bench).ident_audible, heard(&bench)), (false, None));
}

// RNV-007
#[test]
fn the_standby_is_filled_while_it_is_turned_and_exchanged_like_that_for_speech() {
    let mut bench = Bench::new();
    select(&mut bench);
    let look = |bench: &Bench| match bench.nav_view().lower {
        Lower::Standby { window, .. } => (window.channel.value.khz(), window.look),
        other => panic!("{other:?}"),
    };
    assert_eq!(look(&bench), (115_400, Look::Framed));
    bench.act(Action::Inner(1)).unwrap();
    bench.wait(2.75);
    assert_eq!(look(&bench), (115_450, Look::Filled));
    bench.wait(STEP_S);
    assert_eq!(look(&bench), (115_450, Look::Framed));
    bench.press(Key::Transfer).unwrap();
    assert_eq!(bench.nav(), [115_450, 117_400]);
}

// RNV-008, RNV-009, RNV-010
#[test]
fn the_knobs_reach_every_channel_of_the_band_and_none_beyond() {
    let mut bench = Bench::new();
    select(&mut bench);
    let mut seen = Vec::new();
    for _ in 0..10 {
        for _ in 0..20 {
            bench.act(Action::Inner(1)).unwrap();
            seen.push(bench.nav()[1]);
        }
        bench.act(Action::Outer(1)).unwrap();
    }
    seen.sort_unstable();
    let band: Vec<u32> = (108_000..=117_950).step_by(50).collect();
    assert_eq!(seen, band);
    assert_eq!(bench.nav(), [117_400, 115_400], "once round");
    assert_eq!(nav(108_000).to_string(), "108.00");
}
