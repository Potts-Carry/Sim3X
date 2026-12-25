//! Where the fuel calculator and the correction of the flow have their buttons.

use sim_glass::{PageCaps, Rect, Theme};

use sim3x_avionics::command::Command;
use sim3x_avionics::suite::engine::EngineCommand;

use super::super::album::show_page;
use super::super::crew::Crew;
use super::super::ink::{Ink, Word};
use super::super::painted::Shape;
use super::{assert_near, placed, window_above};
use crate::unit::act::{Act, Entry, NumberFor, Page, Popup, Tabs, Tool};

/// The word `text` in `area`, and how far it is from its corner.
fn word(crew: &Crew, area: Rect, text: &str) -> (Word, [f32; 2]) {
    let ink = Ink::of(crew.frame());
    let word = ink.words_in(area).find(|word| word.text == text);
    let word = word.unwrap_or_else(|| panic!("no {text}")).clone();
    let at = [word.at.x - area.x, word.at.y - area.y];
    (word, at)
}

/// Page 95, whose picture is 1.395 times smaller than the display.
#[test]
fn the_correction_of_the_flow_is_laid_out_as_in_the_figure() {
    let mut crew = Crew::aboard();
    crew.open(Popup::Tool(Tool::FlowCalibration));
    let window = window_above(&crew, 200.0);
    assert_near(
        "window",
        [0.0, 0.0, window.w, window.h],
        [0.0, 0.0, 424.0, 240.0],
    );
    let typed = |what| move |act: &Act| *act == Act::Enter(Entry::Number(what));
    let actual = placed(&crew, window, typed(NumberFor::ActualFuel));
    assert_near("Actual", actual, [43.0, 128.0, 135.5, 70.0]);
    let adjustment = placed(&crew, window, typed(NumberFor::FlowAdjustment));
    assert_near("Adjustment", adjustment, [244.5, 128.0, 136.5, 70.0]);
    let groups: Vec<_> = crew.painted_in(window, crate::unit::forms::GROUP);
    let tops: Vec<f32> = groups
        .iter()
        .filter(|mark| mark.shape == Shape::Outline)
        .map(|mark| mark.at.iter().fold(f32::MAX, |top, at| top.min(at.y)) - window.y)
        .collect();
    assert_eq!(tops.len(), 2);
    assert!(tops.iter().all(|top| (top - 49.0).abs() < 1.0), "{tops:?}");
    let (named, at) = word(&crew, window, "Estimated");
    assert!((named.size - PageCaps::ROW).abs() < f32::EPSILON);
    assert!((at[1] - 76.0).abs() < 1.5, "{at:?}");
    // The units are small, and what flows stands over the time it takes.
    let small = |text: &str| word(&crew, window, text).0.size;
    assert!(small("gal") < PageCaps::SMALL && small("hr") < PageCaps::SMALL);
}

/// Pages 88 and 94: the parts of an amount are one button, whose value has a small unit.
#[test]
fn the_parts_of_an_amount_of_fuel_are_one_button() {
    let mut crew = Crew::aboard();
    show_page(&mut crew, Page::Engine);
    crew.tap(&Act::Tab(Tabs::Engine, 1));
    let page = Rect::new(720.0, 60.0, 560.0, 652.0);
    let place = |wanted: &dyn Fn(&Act) -> bool| placed(&crew, page, wanted);
    let remaining = crew.flier.suite.engine.fuel_remaining().unwrap();
    let changed = |more: bool| {
        move |act: &Act| match act {
            Act::Send(Command::Engine(EngineCommand::FuelRemaining(gal))) => {
                (*gal > remaining) == more
            }
            _ => false,
        }
    };
    let typed = |what| move |act: &Act| *act == Act::Enter(Entry::Number(what));
    let less = place(&changed(false));
    let value = place(&typed(NumberFor::FuelRemaining));
    let more = place(&changed(true));
    let used = place(&typed(NumberFor::FuelUsed));
    let reset = Act::Send(Command::Engine(EngineCommand::ResetUsed));
    let reset = place(&|act: &Act| *act == reset);
    let follows = |left: [f32; 4], right: [f32; 4]| {
        (left[0] + left[2] - right[0]).abs() < 0.5 && (left[1] - right[1]).abs() < 0.5
    };
    assert!(
        follows(less, value) && follows(value, more),
        "{less:?} {value:?} {more:?}"
    );
    assert!((used[1] - reset[1]).abs() < 0.5 && reset[0] > used[0]);
    for part in [less, value, more, used, reset] {
        assert!((part[3] - 78.0).abs() < 0.5, "{part:?}");
    }
    let within = Rect::new(page.x + value[0], page.y + value[1], value[2], value[3]);
    let (unit, _) = word(&crew, within, "gal");
    assert!(unit.size < PageCaps::SMALL && unit.colour == Theme::CYAN);
    // One line goes round the three.
    let whole = more[0] + more[2] - less[0];
    let outlined = crew.painted_in(page, Theme::EDGE).into_iter().any(|mark| {
        let least = mark.at.iter().fold(f32::MAX, |least, at| least.min(at.x));
        let most = mark.at.iter().fold(f32::MIN, |most, at| most.max(at.x));
        mark.shape == Shape::Outline && (most - least - whole).abs() < 2.0
    });
    assert!(outlined);
}
