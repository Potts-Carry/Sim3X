//! Where the pages of the setup have their rows and what is in them.

use sim_glass::{Rect, Theme};

use sim3x_avionics::command::{Command, RadioCommand};
use sim3x_avionics::suite::radios::LinkCommand;

use super::super::choosing::opens_list;
use super::super::crew::Crew;
use super::super::ink::Ink;
use super::super::painted::Shape;
use super::{assert_near, placed, window_above};
use crate::unit::act::{Act, Popup, Setup};

const PAGE: Rect = Rect::new(720.0, 60.0, 560.0, 686.0);

/// Page 386, whose figure is 80 pixels narrower: the rows are longer by that, and what is
/// in them is as far from their right end.
#[test]
fn a_setting_is_in_a_row_as_high_as_in_the_figure() {
    let mut crew = Crew::aboard();
    crew.open(Popup::Setup(Setup::Position));
    for (name, y) in [("Location Format", 71.0), ("Map Datum", 195.0)] {
        let field = placed(&crew, PAGE, |act| opens_list(act, name));
        assert_near(name, field, [279.0, y, 265.0, 80.0]);
        let words = Ink::of(crew.frame()).words;
        let word = words.iter().find(|word| word.text == name).unwrap();
        let at = [word.at.x - PAGE.x, word.at.y - PAGE.y, 0.0, 0.0];
        assert_near(name, at, [17.0, y + 40.0, 0.0, 0.0]);
    }
}

fn link(command: LinkCommand) -> Act {
    Act::Send(Command::Radio(RadioCommand::Link(command)))
}

/// Page 278, as narrow.
#[test]
fn the_link_to_the_devices_is_set_up_as_in_the_figure() {
    let mut crew = Crew::aboard();
    crew.open(Popup::Setup(Setup::Devices));
    let part = |crew: &Crew, on| placed(crew, PAGE, |act| *act == link(LinkCommand::Switch(on)));
    assert_near("Off", part(&crew, false), [364.0, 47.0, 94.5, 80.0]);
    assert_near("On", part(&crew, true), [458.5, 47.0, 94.5, 80.0]);
    crew.tap(&link(LinkCommand::Switch(true)));
    crew.pass(0.2);
    let search = placed(&crew, PAGE, |act| *act == link(LinkCommand::Search));
    assert_near("Search", search, [233.5, 47.0, 119.5, 80.0]);
    // One button is lit, and its lamp is as wide as in the figure.
    let lamps = Rect::new(PAGE.x + 364.0, PAGE.y + 47.0, 189.0, 80.0);
    let [_, middle, _] = Theme::LAMP;
    let lit = crew.painted_in(lamps, middle);
    assert!(!lit.is_empty());
    for lamp in lit {
        assert_eq!(lamp.shape, Shape::Filled);
        let sides = lamp.at.iter().map(|at| at.x);
        let right = sides.clone().fold(f32::MIN, f32::max);
        let left = sides.fold(f32::MAX, f32::min);
        assert!(left > PAGE.x + 458.5, "the lamp of the right part");
        assert!((right - left - 63.5).abs() <= 1.0, "{left} {right}");
    }
    let first = crew.flier.suite.radios.wireless.found[0].clone();
    let pair = link(LinkCommand::Pair(first));
    let button = placed(&crew, PAGE, |act| *act == pair);
    assert_near("Not Paired", button, [355.0, 200.0, 189.0, 80.0]);
    // Page 279: the question about the key.
    crew.tap(&pair);
    crew.pass(0.1);
    let asked = window_above(&crew, 300.0);
    assert_near(
        "window",
        [0.0, 0.0, asked.w, asked.h],
        [0.0, 0.0, 448.0, 314.0],
    );
    for (same, x) in [(false, 94.0), (true, 234.0)] {
        let answer = link(LinkCommand::Confirm(same));
        let place = placed(&crew, asked, |act| *act == answer);
        assert_near("answer", place, [x, 232.0, 120.0, 64.0]);
    }
}

/// What is one of two things has a part for each on its button, and only the other one can
/// be chosen.
#[test]
fn a_switch_has_its_two_sides_on_one_button() {
    let mut crew = Crew::aboard();
    crew.open(Popup::Setup(Setup::Navigation));
    let before = crew.flier.suite.fms.crossfill;
    let words = Ink::of(crew.frame()).words;
    let place = |text: &str| {
        let mut found = words.iter().filter(|word| word.text == text);
        found.find(|word| PAGE.contains(word.at)).unwrap().at
    };
    let (off, on) = (place("Off"), place("On"));
    assert!(off.x < on.x && off.y == on.y);
    let [now, other] = if before { [on, off] } else { [off, on] };
    crew.finger(&[now]);
    assert_eq!(crew.flier.suite.fms.crossfill, before);
    crew.finger(&[other]);
    assert_eq!(crew.flier.suite.fms.crossfill, !before);
}
