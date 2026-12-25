//! What the inner ring of the page's knob does on a page, and what the bar says of it.

use sim_glass::{Knob, Rect, Theme, pt};

use super::album::show_page;
use super::crew::Crew;
use super::painted::Shape;
use crate::unit::Key;
use crate::unit::act::waypoint_tab::{CHARTS, FREQUENCIES, INFO};
use crate::unit::act::{Act, Entry, Page, PointFor, Popup, Tabs};

/// Whether the knob is on `act`: a light blue frame stands round it.
fn is_on(crew: &Crew, act: impl Fn(&Act) -> bool) -> bool {
    let mut hits = crew.unit.hits.iter();
    let place = hits.find(|hit| act(&hit.action)).unwrap().rect;
    let around = crew.painted_in(place.inset(-3.0), Theme::FOCUS);
    let mut frames = around
        .iter()
        .filter(|mark| mark.shape == Shape::Outline && mark.at.len() == 4);
    frames.any(|mark| {
        (mark.at[0].x - place.x).abs() < 2.0 && (mark.at[2].x - place.right()).abs() < 2.0
    })
}

/// Pages 153, 267 and 270.
#[test]
fn the_ring_turns_the_tabs_of_an_airport_and_a_press_edits_it_or_chooses_its_chart() {
    let mut crew = Crew::aboard();
    show_page(&mut crew, Page::Waypoint);
    let other = Act::Enter(Entry::Point(PointFor::Look));
    let tab = |crew: &Crew| crew.unit.state.tab(Tabs::Waypoint);
    assert_eq!((tab(&crew), crew.lettered("Tab / Edit WPT")), (INFO, 1));
    assert!(is_on(&crew, |act| *act == other));
    crew.turn(Knob::Right, true, 1);
    assert_eq!(tab(&crew), FREQUENCIES);
    assert!(is_on(&crew, |act| *act == other));
    crew.press(Knob::Right);
    let asked = |crew: &Crew| matches!(crew.top(), Some(Popup::Pad(pad)) if pad.entry == Entry::Point(PointFor::Look));
    assert!(asked(&crew));
    crew.key(Key::Back);
    crew.turn(Knob::Right, true, 20);
    assert_eq!((tab(&crew), crew.lettered("Tab / Chart")), (CHARTS, 1));
    assert!(is_on(&crew, |act| matches!(
        act,
        Act::Open(Popup::Choices(_))
    )));
    crew.press(Knob::Right);
    assert!(matches!(crew.top(), Some(Popup::Choices(_))));
    crew.key(Key::Back);
    crew.turn(Knob::Right, true, -20);
    assert_eq!(tab(&crew), INFO);
}

/// Pages 201 and 203, and p. 208 while something is pointed at.
#[test]
fn a_press_changes_the_weather_that_is_shown_and_its_button_stays_in_sight() {
    let mut crew = Crew::aboard();
    show_page(&mut crew, Page::Weather);
    let shown = |crew: &Crew| crew.unit.state.tab(Tabs::Weather);
    let words = "Zoom Map / Push Change Wx";
    assert_eq!((shown(&crew), crew.lettered(words)), (0, 1));
    let pane = Rect::new(720.0, 60.0, 560.0, 650.0);
    let mut seen = Vec::new();
    loop {
        crew.press(Knob::Right);
        let now = shown(&crew);
        seen.push(now);
        let mut hits = crew.unit.hits.iter();
        let button = hits.find(|hit| hit.action == Act::Tab(Tabs::Weather, now));
        let button = button.unwrap().rect;
        assert!(button.h > 60.0 && pane.contains(button.centre()), "{now}");
        if now == 0 {
            break;
        }
    }
    assert_eq!(seen, (1..13).chain([0]).collect::<Vec<_>>());
    crew.finger(&[pt(900.0, 400.0)]);
    crew.look();
    assert_eq!((crew.lettered(words), crew.lettered("Zoom Map")), (0, 1));
    crew.press(Knob::Right);
    assert_eq!(shown(&crew), 0);
}
