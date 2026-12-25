//! How the flown track is recorded and drawn, and the vector ahead of the aircraft.

use sim3x_avionics::Suite;
use sim3x_avionics::command::{Command, Setting};
use sim3x_avionics::suite::settings::{
    RecordMode, TrackColour, TrackInterval, TrackSetup, TrackVector,
};

use super::super::super::act::{Act, Entry, NumberFor};
use super::super::super::style::duration;
use super::super::map::changed;
use super::{Amount, Field};

/// Seconds one press changes a time by.
const STEP_S: i64 = 30;
/// Shortest and longest vector, seconds.
const VECTOR_S: [i64; 2] = [30, 3_600];
/// Seconds one press changes the interval of the recording by.
const INTERVAL_STEP_S: i64 = 5;
/// Shortest and longest interval of the recording, seconds.
const INTERVAL_S: [i64; 2] = [1, 600];

fn with(setup: TrackSetup, change: impl FnOnce(&mut TrackSetup)) -> Command {
    let mut setup = setup;
    change(&mut setup);
    Command::Set(Setting::Track(setup))
}

/// A choice among kinds, each with what it begins with.
fn kinds<T: Copy>(
    setup: TrackSetup,
    name: &str,
    chosen: usize,
    kinds: &[(&str, T)],
    put: impl Fn(&mut TrackSetup, T),
) -> Field {
    let options = kinds
        .iter()
        .map(|(label, kind)| {
            let set = with(setup, |setup| put(setup, *kind));
            ((*label).to_owned(), Act::SendClose(set))
        })
        .collect();
    Field::new(name, chosen, options)
}

/// `seconds` one step down and one step up, on whole steps and within `limits`.
fn steps(seconds: i64, step: i64, [least, most]: [i64; 2]) -> [i64; 2] {
    let down = (seconds - 1).div_euclid(step) * step;
    let up = (seconds.div_euclid(step) + 1) * step;
    [down, up].map(|value| value.clamp(least, most))
}

fn interval(setup: TrackSetup) -> Field {
    let choices = [
        ("Distance", TrackInterval::Distance(0.5)),
        ("Time", TrackInterval::Time(30)),
        ("Auto", TrackInterval::Auto),
    ];
    let put = |setup: &mut TrackSetup, interval| setup.interval = interval;
    let choose = |chosen| kinds(setup, "Track Interval", chosen, &choices, put);
    match setup.interval {
        TrackInterval::Distance(nm) => {
            let entry = Act::Enter(Entry::Number(NumberFor::TrackEvery));
            choose(0).with(Amount::Typed(format!("{nm:.2} NM"), entry))
        }
        TrackInterval::Time(seconds) => {
            let acts = steps(i64::from(seconds), INTERVAL_STEP_S, INTERVAL_S).map(|seconds| {
                let time = TrackInterval::Time(seconds as u32);
                Act::Send(with(setup, |setup| setup.interval = time))
            });
            let shown = duration(f64::from(seconds));
            choose(1).with(Amount::Stepped(shown, Box::new(acts)))
        }
        TrackInterval::Auto => choose(2),
    }
}

fn vector(setup: TrackSetup) -> Field {
    let choices = [
        ("Off", TrackVector::Off),
        ("Distance", TrackVector::Distance(5.0)),
        ("Time", TrackVector::Time(60)),
    ];
    let put = |setup: &mut TrackSetup, vector| setup.vector = vector;
    let choose = |chosen| kinds(setup, "Track Vector", chosen, &choices, put);
    match setup.vector {
        TrackVector::Off => choose(0),
        TrackVector::Distance(nm) => {
            let entry = Act::Enter(Entry::Number(NumberFor::VectorLength));
            choose(1).with(Amount::Typed(format!("{nm:.2} NM"), entry))
        }
        TrackVector::Time(seconds) => {
            let acts = steps(i64::from(seconds), STEP_S, VECTOR_S).map(|seconds| {
                let time = TrackVector::Time(seconds as u16);
                Act::Send(with(setup, |setup| setup.vector = time))
            });
            let shown = format!("{:02}:{:02}", seconds / 60, seconds % 60);
            choose(2).with(Amount::Stepped(shown, Box::new(acts)))
        }
    }
}

/// The rows of the track log and the track vector.
pub(super) fn rows(suite: &Suite) -> Vec<Field> {
    let map = suite.settings.map;
    let setup = suite.settings.track;
    let show = [("Show", true), ("Hide", false)].map(|(name, on)| {
        let act = Act::All(vec![changed(map, |s| s.track_log = on), Act::Close]);
        (name.to_owned(), act)
    });
    let modes = [("Wrap", RecordMode::Wrap), ("Fill", RecordMode::Fill)];
    let mode = usize::from(setup.record == RecordMode::Fill);
    let colours = TrackColour::ALL.map(|colour| (colour.name(), colour));
    let colour = TrackColour::ALL.iter().position(|c| *c == setup.colour);
    vec![
        Field::new("Track Log", usize::from(!map.track_log), show.to_vec()),
        kinds(setup, "Track Record Mode", mode, &modes, |s, v| {
            s.record = v
        }),
        interval(setup),
        kinds(
            setup,
            "Track Color",
            colour.unwrap_or_default(),
            &colours,
            |s, v| s.colour = v,
        ),
        vector(setup),
    ]
}
