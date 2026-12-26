extern crate std;

use std::vec::Vec;

use super::*;

/// The unit with the page of the settings for speech open.
fn opened(setup: Setup) -> Bench {
    let mut bench = Bench::of(kept(), setup);
    bench.press(Key::Menu).unwrap();
    bench.act(Action::Outer(1)).unwrap();
    bench.press(Key::DoubleKnob).unwrap();
    bench
}

/// The same with the mark on the line `name`.
fn at(name: &str) -> Bench {
    let mut bench = opened(Setup::default());
    while page(&bench).marked.unwrap().as_str() != name {
        bench.act(Action::Outer(1)).unwrap();
    }
    bench
}

fn page(bench: &Bench) -> ComSettingsView {
    match bench.page() {
        Some(PageView::ComSettings(page)) => page,
        other => panic!("{other:?}"),
    }
}

fn settings(bench: &Bench) -> ComSettings {
    bench.radio.memory().com.settings
}

/// The unit with narrow channels, back at its frequencies.
fn narrow() -> Bench {
    let mut bench = at("COM Spacing");
    bench.act(Action::Inner(1)).unwrap();
    bench.press(Key::UpperSoft).unwrap();
    bench
}

// RCM-029, RCM-030, RCM-046
#[test]
fn the_page_has_its_four_lines_and_three_more_only_with_an_intercom() {
    let names = |setup| -> Vec<&str> {
        let items = page(&opened(setup)).items.iter();
        items.map(|item| item.as_str()).collect()
    };
    let four = [
        "COM Squelch",
        "COM Spacing",
        "Sidetone Volume",
        "Sidetone Offset",
    ];
    assert_eq!(names(Setup::default()), four);
    let with = names(Setup {
        has_intercom: true,
        ..Setup::default()
    });
    assert_eq!(with[..4], four);
    assert_eq!(with[4..], ["3D COM", "COM Mutes ICS", "COM Mutes Music"]);
}

// RCM-046
#[test]
fn the_three_lines_of_the_intercom_are_switched_by_the_inner_knob() {
    let mut bench = opened(Setup {
        has_intercom: true,
        ..Setup::default()
    });
    bench.act(Action::Outer(4)).unwrap();
    for _ in 0..3 {
        bench.act(Action::Inner(1)).unwrap();
        bench.act(Action::Outer(1)).unwrap();
    }
    // The mark stayed on the last line, which has been switched once.
    let on = settings(&bench);
    assert_eq!([on.has_3d, on.mutes_intercom, on.mutes_music], [true; 3]);
    bench.act(Action::Inner(1)).unwrap();
    assert!(!settings(&bench).mutes_music);
}

// RCM-001, RCM-002
#[test]
fn the_spacing_is_wide_until_the_inner_knob_changes_it_over() {
    let mut bench = at("COM Spacing");
    let names = [0, 1, 1].map(|clicks| {
        bench.act(Action::Inner(clicks)).unwrap();
        settings(&bench).spacing.as_str()
    });
    assert_eq!(names, ["25 kHz", "8.33 kHz", "25 kHz"]);
}

/// The standby after each of `count` clicks of the inner knob.
fn clicked(bench: &mut Bench, click: i32, count: usize) -> Vec<u32> {
    let mut seen = Vec::new();
    for _ in 0..count {
        bench.act(Action::Inner(click)).unwrap();
        seen.push(bench.com()[1]);
    }
    seen
}

// RCM-003, RCM-007
#[test]
fn with_wide_channels_the_knobs_reach_the_whole_band_and_go_round_at_its_ends() {
    let mut bench = Bench::new();
    let mut seen = Vec::new();
    for _ in 0..19 {
        seen.extend(clicked(&mut bench, 1, 40));
        bench.act(Action::Outer(1)).unwrap();
    }
    seen.sort_unstable();
    let band: Vec<u32> = (118_000..=136_975).step_by(25).collect();
    assert_eq!(seen, band);
    assert_eq!(bench.com(), [119_100, 121_900], "once round");
    bench.act(Action::Outer(-4)).unwrap();
    assert_eq!(bench.com()[1], 136_900);
    bench.act(Action::Outer(1)).unwrap();
    assert_eq!(bench.com()[1], 118_900);
    assert_eq!(
        clicked(&mut bench, 1, 4),
        [118_925, 118_950, 118_975, 118_000]
    );
    assert_eq!(clicked(&mut bench, -1, 1), [118_975]);
}

// RCM-004
#[test]
fn with_narrow_channels_the_inner_knob_stops_at_every_name() {
    let mut bench = narrow();
    let up = clicked(&mut bench, 1, 5);
    assert_eq!(up, [121_905, 121_910, 121_915, 121_925, 121_930]);
    assert_eq!(clicked(&mut bench, -1, 2), [121_925, 121_915]);
    let mut seen = clicked(&mut bench, 1, 160);
    seen.sort_unstable();
    seen.dedup();
    assert_eq!(seen.len(), 160);
    assert!(seen.iter().all(|khz| ComChannel::new(*khz).is_ok()));
    assert_eq!(bench.com()[1], 121_915, "once round");
    bench.act(Action::Outer(15)).unwrap();
    assert_eq!(bench.com()[1], 136_915);
    assert_eq!(clicked(&mut bench, 1, 12).last(), Some(&136_990));
}

// RCM-005, for the two channels of the radio
#[test]
fn back_to_wide_channels_a_narrow_one_becomes_the_wide_one_it_lies_in() {
    let mut bench = narrow();
    bench.act(Action::Inner(3)).unwrap();
    bench.press(Key::Transfer).unwrap();
    assert_eq!(bench.com(), [121_915, 119_100]);
    bench.press(Key::Menu).unwrap();
    bench.act(Action::Outer(1)).unwrap();
    bench.press(Key::DoubleKnob).unwrap();
    bench.act(Action::Outer(1)).unwrap();
    bench.act(Action::Inner(1)).unwrap();
    assert_eq!(bench.com(), [121_900, 119_100]);
}

#[test]
fn a_memory_with_a_narrow_channel_and_wide_spacing_is_put_right() {
    let mut memory = kept();
    memory.com.channels = pair(com(118_010), com(136_990));
    let bench = Bench::of(memory, Setup::default());
    assert_eq!(bench.com(), [118_000, 136_975]);
}

// RCM-019, RCM-020, RCM-021, RKN-042
#[test]
fn a_push_takes_the_threshold_of_the_squelch_into_the_hand_and_gives_it_back() {
    let mut bench = at("COM Squelch");
    let squelch = |bench: &Bench| bench.radio.tuning().unwrap().squelch;
    assert_eq!(bench.double(), ["Item", "", "Push Manual"]);
    assert_eq!(bench.act(Action::Inner(1)), Err(Refused::KeyInhibited));
    assert_eq!(squelch(&bench), Squelch::Automatic);
    bench.press(Key::DoubleKnob).unwrap();
    assert_eq!(bench.double(), ["Item", "", ""]);
    let threshold = |percent| Squelch::Threshold(Percent::new(percent));
    assert_eq!(squelch(&bench), threshold(50));
    assert_eq!(ComSettings::DEFAULT_THRESHOLD, Percent::new(50));
    for (clicks, percent) in [(7, 57), (100, 100), (-300, 0), (20, 20)] {
        bench.act(Action::Inner(clicks)).unwrap();
        assert_eq!(squelch(&bench), threshold(percent));
        assert_eq!(page(&bench).settings.threshold.get(), percent);
    }
    // The small knob goes before both.
    bench.press(Key::SmallKnob).unwrap();
    assert_eq!(squelch(&bench), Squelch::Open);
    bench.press(Key::SmallKnob).unwrap();
    bench.press(Key::DoubleKnob).unwrap();
    assert_eq!(squelch(&bench), Squelch::Automatic);
}

/// The loudness of the own voice while the radio sends, percent.
fn own_voice(mut bench: Bench) -> u8 {
    bench.inputs.talk = [true, false];
    bench.wait(STEP_S);
    bench.radio.com_sound().unwrap().sidetone.unwrap().get()
}

// RCM-031
#[test]
fn the_own_voice_is_heard_only_while_the_radio_sends() {
    let bench = Bench::new();
    assert_eq!(bench.radio.com_sound().unwrap().sidetone, None);
    assert_eq!(own_voice(bench), 50);
}

// RCM-032, RCM-033
#[test]
fn the_offset_of_the_own_voice_is_none_at_first_and_a_quarter_at_most() {
    let mut bench = at("Sidetone Offset");
    let offsets = [0, 10, 100, -30, -100].map(|clicks| {
        bench.act(Action::Inner(clicks)).unwrap();
        settings(&bench).sidetone_offset.get()
    });
    assert_eq!(offsets, [0, 10, 25, -5, -25]);
}

// RCM-034, RCM-035
#[test]
fn the_own_voice_goes_by_the_volume_or_by_the_level_of_the_installer() {
    let mut bench = opened(Setup {
        sidetone: Percent::new(60),
        ..Setup::default()
    });
    bench.act(Action::Outer(3)).unwrap();
    bench.act(Action::Inner(15)).unwrap();
    let mut louder = bench;
    louder.act(Action::Small(30)).unwrap();
    assert_eq!([own_voice(bench), own_voice(louder)], [75, 75]);
    for bench in [&mut bench, &mut louder] {
        bench.act(Action::Outer(-1)).unwrap();
        bench.act(Action::Inner(1)).unwrap();
        assert_eq!(settings(bench).sidetone.as_str(), "Link to COM");
    }
    assert_eq!([own_voice(bench), own_voice(louder)], [65, 95]);
    louder.act(Action::Small(20)).unwrap();
    assert_eq!(own_voice(louder), 100, "no louder than all");
}

// RCM-041
#[test]
fn the_settings_of_a_failed_radio_cannot_be_changed() {
    let mut bench = at("COM Spacing");
    bench.inputs.com_failed = true;
    bench.wait(STEP_S);
    assert_eq!(bench.act(Action::Inner(1)), Err(Refused::UnitFailed));
    assert_eq!(settings(&bench), ComSettings::default());
}

// RME-002, RME-011, RME-014
#[test]
fn the_settings_are_kept_without_supply() {
    let mut bench = at("COM Squelch");
    bench.press(Key::DoubleKnob).unwrap();
    bench.act(Action::Inner(-15)).unwrap();
    for clicks in [1, 1, -8] {
        bench.act(Action::Outer(1)).unwrap();
        bench.act(Action::Inner(clicks)).unwrap();
    }
    let set = ComSettings {
        spacing: Spacing::Narrow,
        is_squelch_by_hand: true,
        threshold: Percent::new(35),
        sidetone: SidetoneBase::ComVolume,
        sidetone_offset: SidetoneOffset::new(-8),
        ..ComSettings::default()
    };
    assert_eq!(settings(&bench), set);
    bench.lose_supply(10.0);
    assert_eq!(settings(&bench), set);
}
