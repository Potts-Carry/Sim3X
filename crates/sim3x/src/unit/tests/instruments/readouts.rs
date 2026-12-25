//! The readouts beside the instruments: what they say before anything is known or selected,
//! the wind, the clock and the altimeter setting.

use sim_glass::{Rect, Theme};

use sim3x_avionics::Command;
use sim3x_avionics::command::{Select, Setting};
use sim3x_avionics::sensed::{Sensed, Standby};
use sim3x_avionics::suite::selections::Selections;
use sim3x_avionics::suite::settings::{TimeFormat, WindView};
use sim3x_avionics::suite::timers::TimerCommand;

use super::super::painted::{Mark, Shape};
use super::{Crew, faulty, full, layout, set_up};

fn words_in(crew: &Crew, area: Rect, colour: sim_glass::Rgba8) -> Vec<String> {
    let marks = crew.painted_in(area, colour).into_iter();
    let words = marks.filter_map(|mark| match mark.shape {
        Shape::Word(word) => Some(word),
        _ => None,
    });
    words.collect()
}

#[test]
fn what_is_not_known_or_selected_after_power_up_has_dashes() {
    let mut crew = full();
    crew.flier.suite.selections = Selections::default();
    crew.flier.fault = |sensed| {
        if let Some(air) = &mut sensed.air {
            air.ias_kt = 0.0;
        }
    };
    crew.pass(0.5);
    let above = |tape: Rect| Rect::new(tape.x, tape.y - 28.0, tape.w, 28.0);
    let altitude = above(layout().altitude);
    assert_eq!(words_in(&crew, altitude, Theme::CYAN), ["_____", "FT"]);
    let speed = above(layout().airspeed);
    assert_eq!(words_in(&crew, speed, Theme::WHITE), ["___", "KT"]);
    // No bug stands on the tape for an altitude nobody selected.
    let bug = |crew: &Crew| {
        let marks = crew.painted_in(layout().altitude, Theme::CYAN);
        let filled = marks.iter().filter(|mark| mark.shape == Shape::Filled);
        filled.filter(|mark| mark.at.len() == 7).count()
    };
    assert_eq!(bug(&crew), 0);
    crew.flier.send(Command::Select(Select::Altitude(3_100.0)));
    crew.flier.fault = |_| {};
    crew.pass(0.5);
    assert_eq!(words_in(&crew, altitude, Theme::CYAN), ["3", "100", "FT"]);
    assert_eq!(bug(&crew), 1);
    let known = words_in(&crew, speed, Theme::WHITE);
    assert!(known[0].parse::<u32>().is_ok(), "{known:?}");
}

#[test]
fn round_gauges_have_the_same_dashes_and_no_mark() {
    let mut crew = full();
    set_up(&mut crew, |pfd| pfd.round_gauges = true);
    crew.flier.suite.selections = Selections::default();
    crew.pass(0.2);
    assert!(crew.reads("_____", Theme::CYAN));
    crew.flier.send(Command::Select(Select::Altitude(4_500.0)));
    crew.pass(0.2);
    assert!(crew.words("_____").is_empty() && crew.reads("4500", Theme::CYAN));
}

/// Not faster than 20 knots the true airspeed says nothing. The indicated airspeed, which the
/// tape shows from 30 knots on, does not decide that.
#[test]
fn a_true_airspeed_of_no_more_than_20_knots_has_dashes() {
    for round_gauges in [false, true] {
        let mut crew = full();
        set_up(&mut crew, |pfd| pfd.round_gauges = round_gauges);
        let mut shows = |fault: fn(&mut Sensed)| {
            crew.flier.fault = fault;
            crew.pass(0.5);
            let label = crew.words("TAS ").into_iter().chain(crew.words("TAS"));
            let at = label.last().unwrap().middle();
            let beside = Rect::centred(at, 160.0, 12.0);
            let words = words_in(&crew, beside, Theme::WHITE);
            words[0].clone()
        };
        let slow = shows(|sensed| sensed.air.as_mut().unwrap().ias_kt = 15.0);
        assert_eq!(slow, "___", "{round_gauges}");
        let faster = shows(|sensed| sensed.air.as_mut().unwrap().ias_kt = 25.0);
        assert!(faster.parse::<u32>().is_ok_and(|kt| kt > 20), "{faster}");
    }
}

/// The arrowheads in the window of the wind, each from its tip.
fn heads(crew: &Crew) -> Vec<Mark> {
    let compass = layout().compass;
    let window = Rect::new(compass.x - 248.0, compass.y - 132.0, 92.0, 48.0);
    let mut marks = crew.painted_in(window, Theme::WHITE);
    marks.retain(|mark| {
        let within = mark.at.iter().all(|at| window.contains(*at));
        mark.shape == Shape::Filled && mark.at.len() == 4 && within
    });
    marks
}

#[test]
fn the_crosswind_stands_above_the_headwind_and_their_arrows_cross() {
    let mut crew = full();
    set_up(&mut crew, |pfd| pfd.wind = WindView::Components);
    let mut blown = |north: f64, east: f64| {
        crew.flier.wind = [north, east];
        crew.pass(40.0);
        let heading = crew.flier.heading_true;
        let wind = crew.flier.suite.flight.wind.unwrap();
        let kt = |value: f64| format!("{:.0}", value.abs());
        let (cross, head) = (wind.from_right_kt(heading), wind.head_kt(heading));
        let at = |text: &str| {
            let compass = layout().compass;
            let window = Rect::new(compass.x - 248.0, compass.y - 132.0, 92.0, 48.0);
            let words = crew.words(text).into_iter();
            let mut inside = words.filter(|word| window.contains(word.at[0]));
            inside.next().unwrap().at[0]
        };
        assert_ne!(kt(cross), kt(head));
        let [vertical, level] = <[Mark; 2]>::try_from(heads(&crew)).unwrap();
        let tips = [vertical.at[0], level.at[0]];
        // A headwind points down the display, one from the right to the left.
        assert!((tips[0].x - tips[1].x).signum() == cross.signum() as f32);
        assert!((tips[0].y - tips[1].y).signum() == head.signum() as f32);
        // Each value stands at its own arrow: beside the level one, under the other.
        let (beside, under) = (at(&kt(cross)), at(&kt(head)));
        assert!((beside.y - tips[1].y).abs() < 0.1 && beside.x > tips[1].x);
        assert!(under.y > tips[0].y + 6.0 && under.y > beside.y);
        [cross > 0.0, head > 0.0]
    };
    // The aircraft flies about east-northeast.
    let felt = [blown(-6.0, -14.0), blown(18.0, 9.0)];
    assert_eq!(felt[0].map(|at| !at), felt[1], "both turned round");
}

#[test]
fn the_clock_in_the_bar_along_the_bottom_tells_the_second() {
    let mut crew = full();
    let mut at = |format: TimeFormat, utc_s: f64| {
        let mut time = crew.flier.suite.settings.time;
        (time.format, time.offset_min) = (format, Some(-300));
        crew.flier.send(Command::Set(Setting::Time(time)));
        crew.pass(0.1);
        // The day the demonstration is flown on begins with a whole number of days.
        crew.flier.suite.sensed.utc_s = Some(20_000.0 * 86_400.0 + utc_s);
        crew.look();
        let marks = crew.painted_in(layout_bar(), Theme::WHITE);
        let words = marks.into_iter().filter_map(|mark| match mark.shape {
            Shape::Word(word) if word.contains(':') => Some(word),
            _ => None,
        });
        words.collect::<Vec<_>>()
    };
    let evening = 26.0 * 3_600.0 + 9.0 * 60.0 + 13.0;
    assert_eq!(at(TimeFormat::Twelve, evening), ["00:00", "9:09:13pm"]);
    assert_eq!(
        at(TimeFormat::Twelve, 5.0 * 3_600.0),
        ["00:00", "12:00:00am"]
    );
    assert_eq!(at(TimeFormat::TwentyFour, evening), ["00:00", "21:09:13"]);
    assert_eq!(at(TimeFormat::Utc, evening), ["00:00", "02:09:13"]);
    assert!(crew.words("UTC").len() == 1 && crew.words("LCL").is_empty());
}

/// The bar along the bottom.
fn layout_bar() -> Rect {
    crate::unit::painter::SCREEN
        .split_bottom(crate::unit::data_bar::STATUS_H)
        .1
}

#[test]
fn the_timer_in_the_bar_is_white_at_rest_and_cyan_while_it_runs() {
    let mut crew = full();
    let colour = |crew: &Crew, text: &str| {
        let words = crew.words(text).into_iter();
        let mut bar = words.filter(|word| layout_bar().contains(word.at[0]));
        bar.next().unwrap().colour
    };
    assert_eq!(colour(&crew, "00:00"), Theme::WHITE);
    crew.flier.send(Command::Timer(TimerCommand::Start));
    crew.pass(3.0);
    assert_eq!(colour(&crew, "00:03"), Theme::CYAN);
    crew.flier.send(Command::Timer(TimerCommand::Stop));
    crew.pass(3.0);
    assert_eq!(colour(&crew, "00:03"), Theme::WHITE);
}

#[test]
fn an_altimeter_setting_taken_over_from_the_standby_is_black_on_cyan() {
    for round_gauges in [false, true] {
        let mut crew = full();
        set_up(&mut crew, |pfd| pfd.round_gauges = round_gauges);
        crew.flier.send(Command::Select(Select::Baro(29.92)));
        crew.flier.fault = |sensed| standby(sensed, 29.92);
        crew.pass(5.0);
        assert!(crew.reads("29.92", Theme::CYAN));
        crew.flier.fault = |sensed| standby(sensed, 30.05);
        crew.pass(0.2);
        let word = crew.words("30.05")[0].clone();
        assert_eq!(word.colour, Theme::BLACK);
        let around = Rect::centred(word.middle(), 120.0, 40.0);
        let ground = crew.painted_in(around, Theme::CYAN);
        assert!(ground.iter().any(|mark| mark.shape == Shape::Filled));
        crew.pass(3.0);
        assert!(crew.reads("30.05", Theme::CYAN), "it has settled");
    }
}

fn standby(sensed: &mut sim3x_avionics::sensed::Sensed, inhg: f64) {
    sensed.standby = Some(Standby {
        air: sensed.air,
        attitude: sensed.attitude,
        baro_inhg: Some(inhg),
    });
}

#[test]
fn the_airspeed_is_yellow_while_its_trend_crosses_the_limit_and_red_beyond_it() {
    let pointer = |crew: &Crew| {
        let tape = layout().airspeed;
        let round = Rect::new(tape.x, layout().centre.y - 20.0, 65.0, 40.0);
        let yellow = words_in(crew, round, Theme::YELLOW).len();
        let red = crew.painted_in(round, Theme::RED).len();
        (yellow > 0, red > 0)
    };
    let mut crew = faulty(|sensed| sensed.air.as_mut().unwrap().ias_kt = 160.0);
    assert_eq!(crew.flier.suite.aircraft.speeds.never_exceed_kt, 163.0);
    crew.pass(20.0);
    assert_eq!(pointer(&crew), (false, false), "steady below the limit");
    crew.flier.suite.flight.accel_kt_s = 1.0;
    crew.look();
    assert_eq!(pointer(&crew), (true, false), "six seconds on it is beyond");
    crew.flier.fault = |sensed| sensed.air.as_mut().unwrap().ias_kt = 164.0;
    crew.pass(20.0);
    assert_eq!(pointer(&crew), (false, true));
}
