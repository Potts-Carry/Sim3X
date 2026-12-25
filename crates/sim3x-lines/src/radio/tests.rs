use super::*;

fn localizer(right: f64, up: Option<f64>) -> Guidance {
    Guidance::Localizer {
        course: Direction::new(0.0).unwrap(),
        right: Offset::new(right).unwrap(),
        up: up.map(|up| SlopeOffset::new(up).unwrap()),
    }
}

fn receiver(signal: Option<NavSignal>) -> NavState {
    let channel = NavChannel::new(110_300).unwrap();
    NavState {
        active: channel,
        standby: channel,
        volume: Volume::new(0.0).unwrap(),
        ident_audible: false,
        monitoring: false,
        signal,
        fault: None,
    }
}

fn signal(guidance: Guidance) -> NavSignal {
    NavSignal {
        channel: NavChannel::new(110_300).unwrap(),
        ident: None,
        guidance,
        distance: None,
    }
}

#[test]
fn a_needle_in_the_middle_is_not_a_missing_signal() {
    let centred = receiver(Some(signal(localizer(0.0, Some(0.0)))));
    assert_ne!(centred, receiver(None));
}

#[test]
fn a_radial_of_zero_is_not_a_missing_signal() {
    let radial = Direction::new(0.0).unwrap();
    let north = receiver(Some(signal(Guidance::Vor { radial })));
    assert_ne!(north, receiver(None));
}

#[test]
fn being_on_the_glide_slope_is_not_having_none() {
    assert_ne!(localizer(0.0, Some(0.0)), localizer(0.0, None));
}

#[test]
fn being_at_the_station_is_not_a_missing_distance() {
    let unknown = signal(localizer(0.0, None));
    let there = NavSignal {
        distance: Miles::new(0.0).ok(),
        ..unknown
    };
    assert_ne!(there, unknown);
}

#[test]
fn a_key_stuck_for_an_unknown_time_is_neither_free_nor_just_pressed() {
    let unknown = Some(StuckKey { held: None });
    let just_pressed = Some(StuckKey {
        held: Seconds::new(0.0).ok(),
    });
    assert_ne!(unknown, None);
    assert_ne!(unknown, just_pressed);
}

#[test]
fn a_stuck_key_and_a_fault_are_told_at_once() {
    let channel = ComChannel::new(121_500).unwrap();
    let stuck = Some(StuckKey { held: None });
    let com = ComState {
        active: channel,
        standby: channel,
        spacing: ComSpacing::Wide,
        volume: Volume::new(0.0).unwrap(),
        squelch_open: false,
        monitoring: false,
        receiving: false,
        sending: false,
        pilot_key: stuck,
        copilot_key: None,
        fault: Some(ComFault::Failed),
    };
    assert_ne!(com, ComState { fault: None, ..com });
    assert_ne!(
        com,
        ComState {
            pilot_key: None,
            copilot_key: stuck,
            ..com
        }
    );
}
