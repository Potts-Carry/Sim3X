//! The box over the attitude that says what the autopilot does.

use sim_glass::{Rect, Rgba8, Theme};

use sim3x_avionics::Command;
use sim3x_avionics::suite::afcs::AfcsKey;

use super::super::painted::Shape;
use super::{Crew, full, layout};

/// The part of the box that belongs to the autopilot itself.
fn place() -> Rect {
    let area = layout().area;
    Rect::new(area.x, area.y, area.w / 2.0 - 60.0, 40.0)
}

/// The colours of the letters of `word` and of the plate behind them, on and off in turn.
fn looks(crew: &mut Crew, word: &str) -> Vec<(Rgba8, Option<Rgba8>)> {
    let mut seen = Vec::new();
    for _ in 0..10 {
        crew.pass(0.1);
        let mut words = crew.words(word);
        words.retain(|mark| place().contains(mark.middle()));
        let [mark] = words.as_slice() else {
            panic!("{word} stands {} times in the box", words.len());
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

/// Letters on a plate, and between two flashes letters in the plate's colour.
fn flashes(crew: &mut Crew, word: &str, letters: Rgba8, plate: Rgba8) {
    let seen = looks(crew, word);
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
    let arms = crew.painted_in(place(), Theme::RED);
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
