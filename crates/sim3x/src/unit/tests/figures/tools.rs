//! Where the pages of the balance and of the messages have their panels and rows.

use sim_glass::{Rect, Theme};

use super::super::crew::Crew;
use super::super::ink::Ink;
use super::super::painted::{Mark, Shape};
use super::{assert_near, from, placed};
use crate::unit::act::{Act, Entry, NumberFor, Popup, Tool};

const PAGE: Rect = Rect::new(720.0, 60.0, 560.0, 686.0);

/// The rectangle round the corners of `mark`.
fn round(mark: &Mark) -> Rect {
    let span = |along: fn(&sim_glass::Point) -> f32| {
        let places = mark.at.iter().map(along);
        let least = places.clone().fold(f32::MAX, f32::min);
        (least, places.fold(f32::MIN, f32::max) - least)
    };
    let ((x, w), (y, h)) = (span(|at| at.x), span(|at| at.y));
    Rect::new(x, y, w, h)
}

/// The frames on the page as wide as `wide`, the highest on the page first.
fn frames(crew: &Crew, wide: f32) -> Vec<[f32; 4]> {
    let painted = crew.painted();
    let outlines = painted.iter().filter(|mark| mark.shape == Shape::Outline);
    let rects = outlines
        .map(round)
        .filter(|rect| PAGE.contains(rect.centre()));
    let mut frames: Vec<[f32; 4]> = rects
        .filter(|rect| (rect.w - wide).abs() < 1.5)
        .map(|rect| from(PAGE, rect))
        .collect();
    frames.sort_by(|a, b| a[1].total_cmp(&b[1]));
    frames.dedup();
    frames
}

/// Page 368.
#[test]
fn the_stations_are_in_rows_beneath_the_graph() {
    let mut crew = Crew::aboard();
    crew.open(Popup::Tool(Tool::WeightBalance));
    let panels = frames(&crew, 550.0);
    let [graph, stations] = panels.as_slice() else {
        panic!("{panels:?}");
    };
    assert_near("graph", *graph, [9.0, 50.0, 550.0, 309.0]);
    assert_near("stations", *stations, [9.0, 365.0, 550.0, 309.0]);
    let rows = frames(&crew, 528.0);
    assert_near("empty aircraft", rows[0], [20.0, 402.5, 528.0, 83.0]);
    assert_near("station", rows[1], [20.0, 493.5, 528.0, 83.0]);
    let entry = Act::Enter(Entry::Number(NumberFor::Station(0)));
    let button = placed(&crew, PAGE, |act| *act == entry);
    assert_near("load", button, [403.5, 494.5, 140.0, 81.0]);
}

/// Page 337.
#[test]
fn a_message_is_in_a_row_beneath_the_line_of_the_title() {
    let mut crew = Crew::aboard();
    crew.flier.fault = |sensed| {
        sensed.demonstration = true;
        sensed.gps = None;
    };
    crew.pass(2.0);
    crew.open(Popup::Messages);
    let panels = frames(&crew, 550.0);
    assert_near("panel", panels[0], [5.0, 134.0, 550.0, 418.0]);
    let rows = frames(&crew, 529.0);
    assert!(rows.len() > 1, "{rows:?}");
    for (index, row) in rows.iter().enumerate() {
        let y = 134.0 + 40.0 + index as f32 * 54.0;
        assert_near("message", *row, [15.0, y, 529.0, 46.0]);
    }
    let first = crew.flier.suite.alerts.messages[0].text.clone();
    let words = Ink::of(crew.frame()).words;
    let word = words.iter().find(|word| word.text == first).unwrap();
    assert_eq!(word.colour, Theme::WHITE);
    let at = [word.at.x - PAGE.x, word.at.y - PAGE.y, 0.0, 0.0];
    assert_near("words", at, [21.0, 196.0, 0.0, 0.0]);
}
