//! The box over the attitude that says what the autopilot does.

use sim_glass::{Rect, Rgba8, Theme};

use sim3x_avionics::Command;
use sim3x_avionics::command::{Select, VnavCommand};
use sim3x_avionics::demo::Flier;
use sim3x_avionics::navdata::NavDb;
use sim3x_avionics::suite::afcs::{AfcsKey, Vertical};
use sim3x_avionics::suite::fms::PlanCommand;
use sim3x_avionics::suite::vnav::VnavProfile;

use super::super::album::instruments::approaching;
use super::super::painted::Shape;
use super::{Crew, follow_localizer, full, layout};

/// The parts of the box: the autopilot at the left, the lateral modes in the middle and the
/// vertical ones at the right, with a white line between each two.
#[derive(Debug, Clone, Copy)]
enum Part {
    Autopilot,
    Lateral,
    Vertical,
}

fn place(crew: &Crew, part: Part) -> Rect {
    let area = layout().area;
    let band = Rect::new(area.x, area.y, area.w, 40.0);
    let mut lines = crew.painted_in(band, Theme::WHITE);
    lines.retain(|mark| {
        let [from, to] = mark.at.as_slice() else {
            return false;
        };
        mark.shape == Shape::Stroke && from.x == to.x && (to.y - from.y).abs() > 15.0
    });
    let mut lines: Vec<_> = lines.iter().map(|line| line.at[0].x).collect();
    lines.sort_by(f32::total_cmp);
    let [first, second] = lines.as_slice() else {
        panic!("the box has {} lines", lines.len());
    };
    let (from, to) = match part {
        Part::Autopilot => (band.x, *first),
        Part::Lateral => (*first, *second),
        Part::Vertical => (*second, band.right()),
    };
    Rect::new(from, band.y, to - from, band.h)
}

/// The colours of the letters of `word` in its `part` of the box and of the plate behind
/// them, on and off in turn.
fn looks_in(crew: &mut Crew, part: Part, word: &str) -> Vec<(Rgba8, Option<Rgba8>)> {
    let mut seen = Vec::new();
    for _ in 0..10 {
        crew.pass(0.1);
        let place = place(crew, part);
        let mut words = crew.words(word);
        words.retain(|mark| place.contains(mark.middle()));
        let [mark] = words.as_slice() else {
            panic!("{word} stands {} times at {part:?}", words.len());
        };
        let around = Rect::centred(mark.middle(), 44.0, 24.0);
        let behind = [Theme::RED, Theme::YELLOW].into_iter().find(|colour| {
            let painted = crew.painted_in(around, *colour);
            painted.iter().any(|mark| mark.shape == Shape::Filled)
        });
        let look = (mark.colour, behind);
        if !seen.contains(&look) {
            seen.push(look);
        }
    }
    seen
}

fn looks(crew: &mut Crew, word: &str) -> Vec<(Rgba8, Option<Rgba8>)> {
    looks_in(crew, Part::Autopilot, word)
}

/// Letters on a plate, and between two flashes letters in the plate's colour.
fn flashes(crew: &mut Crew, word: &str, letters: Rgba8, plate: Rgba8) {
    let seen = looks(crew, word);
    in_turn(&seen, word, letters, plate);
}

fn in_turn(seen: &[(Rgba8, Option<Rgba8>)], word: &str, letters: Rgba8, plate: Rgba8) {
    assert_eq!(seen.len(), 2, "{word}: {seen:?}");
    assert!(seen.contains(&(letters, Some(plate))), "{word}: {seen:?}");
    assert!(seen.contains(&(plate, None)), "{word}: {seen:?}");
}

fn press(crew: &mut Crew, key: AfcsKey) {
    crew.flier.send(Command::Afcs(key));
    crew.pass(0.1);
}

#[test]
fn the_box_says_what_becomes_of_the_autopilot() {
    let mut crew = full();
    assert!(crew.words("AP").is_empty());
    press(&mut crew, AfcsKey::Autopilot);
    assert_eq!(looks(&mut crew, "AP"), [(Theme::GREEN, None)]);
    press(&mut crew, AfcsKey::Disconnect);
    flashes(&mut crew, "AP", Theme::BLACK, Theme::YELLOW);
    crew.pass(6.0);
    assert!(crew.words("AP").is_empty());

    press(&mut crew, AfcsKey::Autopilot);
    crew.flier.servos.available = false;
    crew.pass(0.2);
    flashes(&mut crew, "AP", Theme::WHITE, Theme::RED);
    press(&mut crew, AfcsKey::Acknowledge);
    // The director works on: the autopilot alone is crossed.
    assert_eq!(looks(&mut crew, "AP"), [(Theme::YELLOW, None)]);
    let arms = crew.painted_in(place(&crew, Part::Autopilot), Theme::RED);
    assert_eq!(arms.len(), 2, "both arms of the cross: {arms:?}");
}

#[test]
fn a_lost_attitude_takes_the_director_with_the_autopilot() {
    let mut crew = full();
    press(&mut crew, AfcsKey::Autopilot);
    crew.flier.fault = |sensed| sensed.attitude = None;
    crew.pass(0.2);
    flashes(&mut crew, "AP", Theme::WHITE, Theme::RED);
    press(&mut crew, AfcsKey::Acknowledge);
    flashes(&mut crew, "AFCS", Theme::WHITE, Theme::RED);
    crew.flier.fault = |_| {};
    crew.pass(1.0);
    assert!(crew.words("AFCS").is_empty() && crew.words("AP").is_empty());
}

#[test]
fn each_mode_stands_in_its_part_white_while_it_waits_and_green_in_use() {
    let mut crew = approaching("I09", 12.0, 3.0, 1_900.0);
    follow_localizer(&mut crew);
    crew.flier.send(Command::Select(Select::Heading(101.0)));
    for key in [
        AfcsKey::Autopilot,
        AfcsKey::Heading,
        AfcsKey::Nav,
        AfcsKey::VerticalSpeed,
    ] {
        press(&mut crew, key);
    }
    // The vertical speed gives its place to what waits.
    crew.pass(11.0);
    for (part, word, colour) in [
        (Part::Autopilot, "AP", Theme::GREEN),
        (Part::Lateral, "HDG", Theme::GREEN),
        (Part::Lateral, "LOC", Theme::WHITE),
        (Part::Vertical, "VS", Theme::GREEN),
        (Part::Vertical, "ALTS", Theme::WHITE),
    ] {
        let seen = looks_in(&mut crew, part, word);
        assert_eq!(seen, [(colour, None)], "{word}");
    }
    let vertical = place(&crew, Part::Vertical);
    let across = |word: &str| {
        let mut words = crew.words(word);
        words.retain(|mark| vertical.contains(mark.middle()));
        words[0].middle().x
    };
    assert!(across("VS") < across("ALTS"), "what waits stands behind");

    crew.flier.fault = |sensed| {
        if let Some(attitude) = &mut sensed.attitude {
            attitude.heading_deg = None;
        }
    };
    crew.pass(0.2);
    let seen = looks_in(&mut crew, Part::Lateral, "HDG");
    in_turn(&seen, "HDG", Theme::BLACK, Theme::YELLOW);
    // The plate of the lost mode reaches close to it.
    let instead = looks_in(&mut crew, Part::Lateral, "ROL");
    assert!(instead.iter().all(|(letters, _)| *letters == Theme::GREEN));
}

#[test]
fn a_descent_is_white_until_its_path_is_met_and_green_on_it() {
    let mut crew = full();
    crew.flier = Flier::at(270.0, 9.0, 90.0);
    crew.flier.altitude_ft = 3_000.0;
    crew.on_own_plan();
    let field = crew.flier.world.named("KTST", crew.flier.at).remove(0);
    let descent = VnavProfile {
        waypoint: "KTST".to_owned(),
        rate_fpm: 500.0,
        altitude_ft: 1_500.0,
        above_waypoint: false,
        before_nm: 0.0,
    };
    for command in [
        Command::Plan(PlanCommand::DirectTo(Box::new(field), None)),
        Command::Vnav(VnavCommand::Set(Some(descent))),
        Command::Select(Select::Altitude(1_000.0)),
    ] {
        crew.flier.send(command);
    }
    crew.pass(0.3);
    for key in [
        AfcsKey::Autopilot,
        AfcsKey::Nav,
        AfcsKey::Altitude,
        AfcsKey::VerticalNav,
    ] {
        press(&mut crew, key);
    }
    for (word, colour) in [("ALT", Theme::GREEN), ("VNAV", Theme::WHITE)] {
        let seen = looks_in(&mut crew, Part::Vertical, word);
        assert_eq!(seen, [(colour, None)], "{word}");
    }
    let on_path = |flier: &Flier| flier.suite.afcs.vertical == Vertical::Profile;
    assert!(crew.flier.fly_until(300.0, on_path));
    // For ten seconds a change that came by itself flashes.
    crew.pass(11.0);
    let seen = looks_in(&mut crew, Part::Vertical, "VNAV");
    assert_eq!(seen, [(Theme::GREEN, None)]);
}
