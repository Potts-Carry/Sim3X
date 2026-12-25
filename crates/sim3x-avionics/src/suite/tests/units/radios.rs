//! The two communication radios and the two navigation receivers.

use super::*;
use crate::sensed::{Broadcasts, Word};
use crate::suite::radios::Band;

const RADIOS: [TunerId; 4] = [
    TunerId::Com(0),
    TunerId::Com(1),
    TunerId::Nav(0),
    TunerId::Nav(1),
];

/// Everything that can be asked of the radio `id`, last a new frequency in use.
fn commands(id: TunerId) -> Vec<RadioCommand> {
    let khz = match id {
        TunerId::Com(_) => 124_700,
        TunerId::Nav(_) => 113_400,
    };
    let mut commands = vec![
        RadioCommand::Swap(id),
        RadioCommand::Standby(id, khz),
        RadioCommand::Volume(id, 0.3),
        RadioCommand::Active(id, khz),
    ];
    if let TunerId::Com(_) = id {
        commands.insert(0, RadioCommand::Monitor(id, true));
        commands.insert(0, RadioCommand::Squelch(id, true));
    }
    commands
}

/// Somebody reads out a broadcast on every frequency.
fn read_out(sensed: &mut Sensed) {
    let words = Broadcasts {
        active: vec![Word::Digit(1)],
        standby: vec![Word::Digit(2)],
    };
    sensed.broadcasts = [words.clone(), words];
}

#[test]
fn one_that_is_not_heard_refuses_every_command_and_the_others_take_theirs() {
    let [com1, com2, nav1, nav2] = RADIOS;
    for (failure, lost) in [
        ("com1-power", vec![com1]),
        ("com2-power", vec![com2]),
        ("nav1-power", vec![nav1]),
        ("nav2-power", vec![nav2]),
        ("radio1-link", vec![com1, nav1]),
        ("radio2-link", vec![com2, nav2]),
    ] {
        let mut flier = Flier::touring();
        let before = flier.suite.clone();
        switch(&mut flier, failure, true);
        for id in RADIOS {
            let silent = lost.contains(&id);
            let expected = if silent {
                Err(Refusal::UnitSilent)
            } else {
                Ok(())
            };
            for command in commands(id) {
                let done = ask(&mut flier, command.clone());
                assert_eq!(done, expected, "{failure} {command:?}");
            }
            let was = before.radios.tuner(id).unwrap();
            assert_eq!(flier.suite.radios.tuner(id).unwrap() == was, silent);
        }
        flier.fly(1.0);
        let suite = &flier.suite;
        for id in &lost {
            assert_eq!(suite.radios.tuner(*id), before.radios.tuner(*id));
        }
        assert_eq!(suite.radios.transponder, before.radios.transponder);
        assert_eq!(suite.fms.plan, before.fms.plan);
        assert_eq!(suite.fms.steering, Steering::External);
        assert!(suite.sensed.traffic.is_some() && suite.sensed.weather.is_some());
        // It takes everything again as soon as it is heard.
        switch(&mut flier, failure, false);
        for command in lost.into_iter().flat_map(commands) {
            assert_eq!(ask(&mut flier, command.clone()), Ok(()), "{command:?}");
        }
    }
}

/// The words of a broadcast go with the radio, and what the audio panel does with the radio
/// can still be chosen.
#[test]
fn nothing_is_read_out_on_a_radio_that_is_not_heard() {
    for (failure, n) in [
        ("com1-power", 0),
        ("com2-power", 1),
        ("radio1-link", 0),
        ("radio2-link", 1),
    ] {
        let mut flier = Flier::touring();
        flier.fault = read_out;
        flier.fly(STEP_S);
        let read = |flier: &Flier| {
            let broadcasts = &flier.suite.sensed.broadcasts;
            [0, 1].map(|n| broadcasts[n] != Broadcasts::default())
        };
        assert_eq!(read(&flier), [true; 2]);
        switch(&mut flier, failure, true);
        assert_eq!(read(&flier), [n != 0, n != 1], "{failure}");
        for command in [
            RadioCommand::Hear(TunerId::Com(n), true),
            RadioCommand::Microphone(n),
        ] {
            assert_eq!(ask(&mut flier, command.clone()), Ok(()), "{command:?}");
        }
        switch(&mut flier, failure, false);
        assert_eq!(read(&flier), [true; 2], "{failure}");
    }
}

#[test]
fn the_needle_goes_with_its_receiver_and_the_source_stays() {
    let tune = RadioCommand::Active(TunerId::Nav(1), VOR_KHZ);
    for failure in ["nav2-power", "radio2-link"] {
        let mut flier = Flier::at(180.0, 25.0, 0.0);
        assert_eq!(ask(&mut flier, tune.clone()), Ok(()));
        flier.send(Command::Nav(NavCommand::Source(NavSource::Vloc(1))));
        flier.fly(STEP_S);
        assert!(flier.suite.nav.cdi.right.is_some());
        switch(&mut flier, failure, true);
        flier.fly(10.0);
        let nav = &flier.suite.nav;
        assert_eq!((nav.source, nav.cdi.right), (NavSource::Vloc(1), None));
        switch(&mut flier, failure, false);
        let nav = &flier.suite.nav;
        assert_eq!(nav.source, NavSource::Vloc(1), "{failure}");
        assert!(nav.cdi.right.is_some(), "{failure}");
    }
}

/// A knob works out the next channel from the one that is shown: each click has to find the
/// one before it, however soon it comes.
#[test]
fn a_click_finds_the_one_before_it() {
    for between_s in [0.0, STEP_S] {
        let mut flier = Flier::touring();
        let com = TunerId::Com(0);
        assert_eq!(ask(&mut flier, RadioCommand::Standby(com, 124_700)), Ok(()));
        for khz in [124_725, 124_750, 124_775] {
            let shown = flier.suite.radios.com[0].standby_khz;
            let turned = Band::Com.turned_channel(shown, 1);
            assert_eq!(ask(&mut flier, RadioCommand::Standby(com, turned)), Ok(()));
            assert_eq!(flier.suite.radios.com[0].standby_khz, khz);
            flier.fly(between_s);
            assert_eq!(flier.suite.radios.com[0].standby_khz, khz);
        }
    }
}

#[test]
fn a_swap_finds_the_frequency_that_was_just_put_in_standby() {
    for between_s in [0.0, STEP_S] {
        let mut flier = Flier::at(180.0, 25.0, 0.0);
        let nav = TunerId::Nav(1);
        let was = flier.suite.radios.nav[1].active_khz;
        assert_eq!(ask(&mut flier, RadioCommand::Standby(nav, VOR_KHZ)), Ok(()));
        flier.fly(between_s);
        assert_eq!(ask(&mut flier, RadioCommand::Swap(nav)), Ok(()));
        let tuned = |flier: &Flier| {
            let tuner = &flier.suite.radios.nav[1];
            (tuner.active_khz, tuner.standby_khz)
        };
        assert_eq!(tuned(&flier), (VOR_KHZ, was));
        assert!(flier.suite.sensed.nav[1].is_none(), "not heard yet");
        flier.fly(STEP_S);
        assert_eq!(tuned(&flier), (VOR_KHZ, was));
        assert!(flier.suite.sensed.nav[1].is_some());
    }
}
