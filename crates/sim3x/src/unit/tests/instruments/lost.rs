//! What has no value, as the guide's figure on p. 392 shows it with everything failed.

use sim_glass::{FlightCaps, Lost, Point, Rect, Theme, pt};

use super::super::ink::{Fill, Ink, Line};
use super::{Crew, faulty, layout};

fn failed() -> Crew {
    faulty(|sensed| {
        (sensed.air, sensed.attitude) = (None, None);
        sensed.engine.manifold_inhg = None;
    })
}

/// The two lines of the cross over `field`.
fn cross(ink: &Ink, field: Rect) -> [Line; 2] {
    let over = |line: &&Line| {
        let steep = |at: &Point| (at.y - field.centre().y).abs() > field.h * 0.3;
        line.colour == Theme::RED
            && line
                .points
                .iter()
                .all(|at| field.contains(*at) && steep(at))
    };
    let lines: Vec<_> = ink.lines.iter().filter(over).cloned().collect();
    lines.try_into().expect("two lines")
}

/// What is filled in `field` with the colour that `look` leaves of white.
fn white(ink: &Ink, field: Rect, look: Lost) -> Vec<Fill> {
    let white = |fill: &&Fill| fill.colour == look.over(Theme::WHITE) && field.contains(fill.at);
    ink.fills.iter().filter(white).cloned().collect()
}

#[test]
fn each_cross_is_as_wide_as_its_field_allows_and_keeps_off_the_corners() {
    let crew = failed();
    let ink = Ink::of(crew.frame());
    let at = layout();
    // From the figure, whose fields are as large as ours: width and distance from the side.
    let dial = Rect::new(8.0, 72.0, 146.0, 146.0);
    for (name, field, wide, aside) in [
        ("airspeed", at.airspeed, 4.6, 8.1),
        ("altitude", at.altitude, 4.6, 7.0),
        ("attitude", at.between_tapes(), 9.2, 11.5),
        ("manifold", dial, 6.7, 10.8 + 3.0),
    ] {
        let lines = cross(&ink, field);
        let left = lines[0]
            .points
            .iter()
            .map(|at| at.x)
            .fold(f32::MAX, f32::min)
            - field.x;
        for line in &lines {
            assert!((line.width - wide).abs() < 0.8, "{name}: {}", line.width);
        }
        assert!((left - aside).abs() < 3.0, "{name}: {left}");
    }
}

#[test]
fn the_marks_of_a_tape_without_a_value_show_through_the_red() {
    let crew = failed();
    let ink = Ink::of(crew.frame());
    let at = layout();
    let ground = |field: Rect, look: Lost| {
        let black = look.over(Theme::BLACK);
        let whole = |fill: &&Fill| fill.colour == black && fill.over.w > field.w * 0.9;
        ink.fills
            .iter()
            .filter(whole)
            .any(|fill| field.contains(fill.at))
    };
    for field in [at.airspeed, at.altitude, at.between_tapes(), at.vertical] {
        assert!(ground(field, Lost::INSTRUMENT));
    }
    // The airspeed counts from nothing at its middle up, the altitude both ways.
    let speeds = white(&ink, at.airspeed, Lost::INSTRUMENT);
    let heights = white(&ink, at.altitude, Lost::INSTRUMENT);
    assert!(speeds.iter().all(|mark| mark.at.y <= at.centre.y + 0.1));
    assert_eq!(speeds.len(), 7);
    let above = heights
        .iter()
        .filter(|mark| mark.at.y < at.centre.y - 1.0)
        .count();
    assert_eq!((above, heights.len()), (11, 23));
    // The scale of bank and the aircraft stay too.
    let yellow = Lost::INSTRUMENT.over(Theme::YELLOW);
    assert!(
        ink.fills
            .iter()
            .filter(|fill| fill.colour == yellow)
            .count()
            >= 4
    );
}

#[test]
fn the_words_of_a_lost_instrument_stand_where_the_figure_has_them() {
    let crew = failed();
    let ink = Ink::of(crew.frame());
    let at = layout();
    let word = ink
        .words
        .iter()
        .find(|word| word.text == "ATTITUDE FAIL")
        .unwrap();
    assert_eq!((word.colour, word.size), (Theme::YELLOW, FlightCaps::TAPE));
    assert!((at.centre.y - word.at.y - 43.5).abs() < 2.0);
    // Down a tape both words have the same middle, a little beneath that of the tape.
    for (tape, first) in [(at.airspeed, "AIRSPEED"), (at.altitude, "ALTITUDE")] {
        for (text, aside) in [(first, -16.0), ("FAIL", 16.0)] {
            let column = Rect::centred(pt(tape.centre().x + aside, tape.centre().y), 8.0, tape.h);
            let mut letters: Vec<_> = ink.words_in(column).collect();
            letters.retain(|letter| letter.colour == Theme::YELLOW);
            let down: String = letters.iter().map(|letter| letter.text.as_str()).collect();
            assert_eq!(down, text);
            let [top, foot] = [letters[0].at.y, letters[letters.len() - 1].at.y];
            let middle = (top + foot) / 2.0 - tape.centre().y;
            assert!((middle - 8.0).abs() < 2.0, "{text}: {middle}");
        }
    }
}
