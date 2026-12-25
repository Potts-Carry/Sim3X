//! What the two tapes and the round gauges show while there are no data of the air.

use sim_glass::{Rect, Theme};

use super::super::painted::{Mark, Shape};
use super::{Crew, faulty, full, layout, set_up};

#[test]
fn without_air_data_the_airspeed_and_the_altitude_are_crossed_with_their_names() {
    let arms = |crew: &Crew, at: Rect| {
        let marks = crew.painted_in(at, Theme::RED);
        let far = |mark: &&Mark| (mark.at[0].x - mark.at[1].x).abs() > 0.9 * at.w;
        let strokes = marks.iter().filter(|mark| mark.shape == Shape::Stroke);
        strokes.filter(far).count()
    };
    let at = layout();
    let tapes = [(at.airspeed, "AIRSPEED"), (at.altitude, "ALTITUDE")];
    let whole = full();
    let mut crew = faulty(|sensed| sensed.air = None);
    for (tape, name) in tapes {
        assert_eq!((arms(&whole, tape), arms(&crew, tape)), (0, 2), "{name}");
        // Each word stands in a column of its own.
        let mut letters = crew.painted_in(tape, Theme::YELLOW);
        letters.sort_by(|a, b| {
            let [a, b] = [a.at[0], b.at[0]];
            a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y))
        });
        let letters = letters.iter().filter_map(|mark| match &mark.shape {
            Shape::Word(letter) => Some(letter.as_str()),
            _ => None,
        });
        assert_eq!(letters.collect::<String>(), format!("{name}FAIL"));
    }
    set_up(&mut crew, |pfd| pfd.round_gauges = true);
    for (_, name) in tapes {
        let word = crew.words(name)[0].clone();
        assert_eq!(word.colour, Theme::YELLOW, "{name}");
        let gauge = Rect::centred(word.middle(), 150.0, 150.0);
        assert_eq!(arms(&crew, gauge), 2, "{name}");
    }
}
