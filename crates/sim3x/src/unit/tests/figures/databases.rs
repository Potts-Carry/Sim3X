//! Where the pages of the databases have their lines, their rows and their button.

use sim_glass::Rect;

use sim3x_avionics::suite::updates::DatabaseCommand;

use super::super::crew::Crew;
use super::super::databases::{card, question, send, tell};
use super::super::ink::Ink;
use super::super::painted::Shape;
use super::{assert_near, placed};
use crate::unit::act::{Act, Popup, Tool};
use crate::unit::painter::SCREEN;

/// Page 381.
#[test]
fn the_lines_of_the_databases_begin_where_they_do_in_the_figure() {
    let mut crew = Crew::aboard();
    crew.open(Popup::Tool(Tool::Databases));
    let page = Rect::new(720.0, 60.0, 560.0, 686.0);
    let words = Ink::of(crew.frame()).words;
    for (line, y) in [
        ("Demonstration Country Cycle 2701", 50.0),
        ("Effective 01-JAN-2027 to 31-DEC-2027", 70.0),
        ("Terminal Charts Cycle 2701", 110.0),
    ] {
        let word = words
            .iter()
            .find(|word| word.text == line && page.contains(word.at));
        let at = word.unwrap().at;
        let found = [at.x - page.x, at.y - page.y, 0.0, 0.0];
        assert_near(line, found, [10.0, y, 0.0, 0.0]);
    }
}

/// Page 382, whose figure is as wide as a narrower display: the rows end as far from the
/// right side.
#[test]
fn the_databases_on_the_card_are_in_rows_as_high_as_in_the_figure() {
    let mut crew = Crew::at_startup();
    tell(&mut crew, DatabaseCommand::Slot(card()));
    for (file, y) in [("a", 47.0), ("c", 191.0)] {
        let row = placed(&crew, SCREEN, |act| *act == Act::Open(question(file)));
        assert_near(file, row, [7.0, y, SCREEN.w - 13.0, 64.0]);
    }
    let all = send(DatabaseCommand::UpdateAll);
    let button = placed(&crew, SCREEN, |act| *act == all);
    let left = (SCREEN.w - 162.0) / 2.0;
    assert_near("Update All", button, [left, 768.0 - 55.0, 162.0, 43.0]);
}

/// Pages 17 and 188, whose pictures are 2.06 and 1.455 times smaller than the display by the
/// letters in them.
#[test]
fn the_databases_told_at_first_are_laid_out_as_in_the_figures() {
    let crew = Crew::at_startup();
    let ink = Ink::of(crew.frame());
    let word = |text: &str| {
        let found = ink.words.iter().find(|word| word.text.starts_with(text));
        found.unwrap_or_else(|| panic!("no {text}")).at
    };
    let title = word("Databases");
    let panel = Rect::new(SCREEN.centre().x - 300.0, 150.0, 600.0, 503.0);
    let from = |at: sim_glass::Point| [at.x - panel.x, at.y - panel.y, 0.0, 0.0];
    assert_near("title", from(title), [300.0, 16.0, 0.0, 0.0]);
    for (name, down) in [
        ("Demonstration Country", 45.5),
        ("Terminal Charts", 76.4),
        ("Low Enroute Charts", 230.9),
    ] {
        assert_near(name, from(word(name)), [55.5, down, 0.0, 0.0]);
    }
    let [caution, ground] = ["CAUTION", "All map"].map(|text| word(text).y);
    let rules = crew.painted_in(panel, crate::unit::forms::GROUP);
    let rules: Vec<f32> = rules
        .iter()
        .filter(|mark| mark.shape == Shape::Stroke && mark.at[1].x - mark.at[0].x > 500.0)
        .map(|mark| mark.at[0].y)
        .collect();
    assert_eq!(rules.len(), 2);
    assert!(rules.iter().any(|y| (caution - y - 13.1).abs() < 0.5));
    assert!(rules.iter().any(|y| (ground - y - 16.3).abs() < 0.5));
}
