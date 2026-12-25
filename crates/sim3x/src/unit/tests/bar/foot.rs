//! The bar along the bottom.

use sim_glass::{Faces, Rect, Rgba8, Theme};

use sim3x_avionics::command::{Command, RadioCommand, Setting};
use sim3x_avionics::suite::radios::LinkCommand;
use sim3x_avionics::suite::settings::TimeFormat;

use super::super::crew::Crew;
use super::super::ink::{Fill, Ink};
use super::super::lettering::{Lettered, lettered};
use crate::unit::Key;
use crate::unit::act::{Act, Page, Popup, Setup};
use crate::unit::data_bar::{STATUS_H, messages_field};
use crate::unit::painter::SCREEN;

/// The bar along the bottom.
fn foot() -> Rect {
    SCREEN.split_bottom(STATUS_H).1
}

/// The words of the bar from left to right, with what their letters cover.
fn words(crew: &Crew) -> Vec<(String, Rect)> {
    let faces = Faces::load().unwrap();
    let all = lettered(&faces, crew.frame()).into_iter();
    let words = all.filter_map(|Lettered { text, over, .. }| Some((text, over?)));
    let mut words: Vec<_> = words
        .filter(|(text, over)| !text.is_empty() && foot().contains(over.centre()))
        .collect();
    words.sort_by(|(_, one), (_, other)| one.x.total_cmp(&other.x));
    words
}

/// The upright lines between the fields, from left to right.
fn lines(crew: &Crew) -> Vec<f32> {
    let ink = Ink::of(crew.frame());
    let upright = |fill: &&Fill| {
        let Rect { w, h, .. } = fill.over;
        foot().contains(fill.at) && w == 1.0 && h > 15.0
    };
    let mut lines: Vec<f32> = ink.fills.iter().filter(upright).map(|f| f.over.x).collect();
    lines.sort_by(f32::total_cmp);
    lines
}

/// What the bar says beside the knobs, left and right.
fn knobs(crew: &Crew) -> [Vec<String>; 2] {
    let lines = lines(crew);
    let words = words(crew);
    let beside = |is: &dyn Fn(f32) -> bool| {
        let words = words.iter().filter(|(_, over)| is(over.centre().x));
        words.map(|(text, _)| text.clone()).collect()
    };
    [
        beside(&|x| x < lines[0]),
        beside(&|x| x > lines[lines.len() - 1]),
    ]
}

/// The arms of the signs in the bar that reach to the left and to the right of a ring.
fn arms(crew: &Crew) -> usize {
    let ink = Ink::of(crew.frame());
    let arm = |fill: &&Fill| foot().contains(fill.at) && fill.over.h == 2.0;
    let cyan = ink.fills.iter().filter(|fill| fill.colour == Theme::CYAN);
    cyan.filter(arm).count()
}

/// The widths are those of p. 77, and the row stands in the middle as on pp. 47, 139, 392
/// and 402. The widest values are those of a timer that ran for hours, of deep cold and of
/// a clock with both halves of the day.
#[test]
fn it_is_a_row_of_fields_with_a_line_at_each_end() {
    let mut crew = Crew::aboard();
    assert_eq!(lines(&crew), [423.0, 532.0, 625.0, 763.0, 856.0]);
    let mut settings = crew.flier.suite.settings.clone();
    settings.time.format = TimeFormat::Twelve;
    settings.time.offset_min = Some(0);
    settings.units.fahrenheit = true;
    crew.flier.send(Command::Set(Setting::Time(settings.time)));
    crew.flier
        .send(Command::Set(Setting::Units(settings.units)));
    crew.pass(0.1);
    crew.flier.suite.timers.user.elapsed_s = 9.0 * 3_600.0 + 59.0 * 60.0 + 58.0;
    crew.flier.suite.sensed.utc_s = Some(20_000.0 * 86_400.0 + 12.0 * 3_600.0 + 48.0 * 60.0);
    crew.flier.suite.sensed.air.as_mut().unwrap().oat_c = Some(-40.0);
    crew.look();
    let lines = lines(&crew);
    let words = words(&crew);
    let said = [["TMR", "9:59:58"], ["OAT", "-40°F"], ["LCL", "12:48:00pm"]];
    for (field, [name, value]) in said.into_iter().enumerate() {
        let inside = words.iter().filter(|(_, over)| {
            let x = over.centre().x;
            x > lines[field] && x < lines[field + 1]
        });
        let inside: Vec<_> = inside.collect();
        let [(left, label), (right, shown)] = inside[..] else {
            panic!("{inside:?}")
        };
        assert_eq!((left.as_str(), right.as_str()), (name, value));
        assert!((label.x - lines[field] - 6.3).abs() < 0.1);
        assert!((lines[field + 1] + 1.0 - shown.right() - 6.3).abs() < 0.1);
        assert!(shown.x - label.right() > 5.0, "{name} beside {value}");
        let white = Ink::of(crew.frame());
        let label = white.words_in(foot()).find(|word| word.text == name);
        assert_eq!(label.unwrap().colour, Theme::WHITE);
    }
}

#[test]
fn the_way_to_the_messages_can_hardly_be_seen_while_there_are_none() {
    let mut crew = Crew::aboard();
    let shown = |crew: &Crew| {
        let ink = Ink::of(crew.frame());
        let field = messages_field(foot());
        let word = ink.words_in(field).next().map(|word| word.colour);
        let plate = |fill: &Fill| field.contains(fill.at) && fill.colour == Theme::YELLOW;
        (word.unwrap(), ink.fills.iter().any(plate))
    };
    let (Rgba8 { r, g, b, .. }, plate) = shown(&crew);
    assert!(!plate && [r, g, b].iter().all(|part| (75..=88).contains(part)));
    crew.flier.gps = false;
    crew.pass(2.0);
    let mut looks = Vec::new();
    for _ in 0..10 {
        crew.pass(0.1);
        let look = shown(&crew);
        if !looks.contains(&look) {
            looks.push(look);
        }
    }
    looks.sort_by_key(|(_, plate)| *plate);
    assert_eq!(looks, [(Theme::YELLOW, false), (Theme::BLACK, true)]);
    crew.tap(&Act::Open(Popup::Messages));
    crew.key(Key::Back);
    crew.pass(0.5);
    assert_eq!(
        shown(&crew),
        (Theme::YELLOW, false),
        "read, and still there"
    );
}

/// Pages 18, 79, 153, 270, 286, 337, 392 and 402.
#[test]
fn the_sign_between_two_words_has_an_arm_to_each_and_none_where_both_rings_do_the_same() {
    let mut crew = Crew::aboard();
    assert_eq!(knobs(&crew)[0], ["Heading", "Altitude"]);
    assert_eq!(knobs(&crew)[1], ["Zoom Map", "Select Page"]);
    assert_eq!(arms(&crew), 4);
    crew.unit.state.show(Page::Plan);
    crew.look();
    assert_eq!(knobs(&crew)[1], ["Move Selector", "Select Page"]);
    crew.open(Popup::Setup(Setup::Map));
    assert_eq!(knobs(&crew)[1], ["Move Selector"]);
    assert_eq!(arms(&crew), 2, "the sign of the other knob");
    crew.key(Key::Back);
    // The maker's picture of the main menu, and the manual's of the setup.
    for menu in [Popup::MainMenu, Popup::SetupMenu] {
        crew.open(menu);
        assert_eq!(knobs(&crew)[1], ["Scroll List"]);
        crew.key(Key::Back);
    }
    crew.hold(Key::Back);
    assert_eq!(knobs(&crew), [vec!["Heading", "Altitude"], vec!["Baro"]]);
    assert_eq!(arms(&crew), 3);
}

#[test]
fn a_device_that_is_connected_has_its_sign_beside_the_messages() {
    let mut crew = Crew::aboard();
    let sign = |crew: &Crew| {
        let after = messages_field(foot()).right();
        let ink = Ink::of(crew.frame());
        let near = ink.fills.iter().filter(|fill| {
            foot().contains(fill.at) && (after + 2.0..after + 40.0).contains(&fill.at.x)
        });
        near.count() > 0
    };
    let link = |crew: &mut Crew, command: LinkCommand| {
        let link = Command::Radio(RadioCommand::Link(command));
        crew.flier.send(link);
        crew.pass(0.1);
    };
    link(&mut crew, LinkCommand::Switch(true));
    link(&mut crew, LinkCommand::Pair("Tablet".into()));
    assert!(!sign(&crew));
    link(&mut crew, LinkCommand::Confirm(true));
    assert!(sign(&crew));
    link(&mut crew, LinkCommand::Disconnect("Tablet".into()));
    assert!(!sign(&crew));
}
