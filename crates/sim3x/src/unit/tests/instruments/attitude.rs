//! The attitude indicator as it stands on the sky and the ground.

use sim_glass::{Point, Rect, Rgba8, Theme, pt};

use sim3x_avionics::Command;
use sim3x_avionics::suite::afcs::AfcsKey;

use super::super::painted::{Mark, Shape};
use super::{Crew, full, hold_attitude, layout, set_up};

/// The attitudes that show the five and the ten above the horizon and below it.
const PITCHES: [f64; 2] = [7.5, -7.5];

/// An attitude over the terrain or over plain blue and brown.
fn held(terrain: bool, roll: f64, pitch: f64) -> Crew {
    let mut crew = full();
    set_up(&mut crew, |pfd| pfd.synthetic_vision = terrain);
    hold_attitude(&mut crew, roll, pitch);
    crew
}

/// The lines of the pitch scale with the wings level, each with its corners from left to right.
fn lines(crew: &Crew) -> Vec<Mark> {
    let centre = layout().centre;
    let mut painted = crew.painted();
    painted.retain(|mark| {
        let white = Rgba8 {
            a: 255,
            ..mark.colour
        } == Theme::WHITE;
        let widest = mark.at.iter().map(|at| (at.x - centre.x).abs());
        let widest = widest.fold(0.0, f32::max);
        let near = mark.at.iter().all(|at| (at.y - centre.y).abs() < 112.0);
        mark.shape == Shape::Stroke
            && white
            && near
            && (10.0..40.0).contains(&widest)
            && (mark.middle().x - centre.x).abs() < 0.1
    });
    painted
}

/// How far below the aircraft symbol a mark lies: its first corner that is no bent end.
fn below(mark: &Mark) -> f32 {
    mark.at[mark.at.len() / 2].y - layout().centre.y
}

#[test]
fn each_number_on_the_sky_and_on_the_ground_stands_on_its_dark_edge() {
    for (terrain, pitch) in PITCHES.into_iter().flat_map(|p| [(true, p), (false, p)]) {
        let painted = held(terrain, 0.0, pitch).painted();
        let ten = |mark: &Mark| {
            mark.shape == Shape::Word("10".to_owned())
                && Rgba8 {
                    a: 255,
                    ..mark.colour
                } == Theme::WHITE
                && Rect::centred(layout().centre, 200.0, 220.0).contains(mark.middle())
        };
        let tens: Vec<_> = (0..painted.len()).filter(|i| ten(&painted[*i])).collect();
        assert_eq!(tens.len(), 2, "{terrain} {pitch}");
        for at in tens {
            // Each digit has its own edge, painted right before the number.
            let [one, nought] = [&painted[at - 2], &painted[at - 1]];
            assert_eq!(one.shape, Shape::Word("1".to_owned()));
            assert_eq!(nought.shape, Shape::Word("0".to_owned()));
            for edge in [one, nought] {
                assert_eq!(
                    edge.colour,
                    Theme::with_alpha(Theme::BLACK, painted[at].colour.a)
                );
            }
            let left = painted[at].middle().x;
            assert!(left < one.middle().x && one.middle().x < nought.middle().x);
        }
    }
}

#[test]
fn the_words_on_the_sky_have_an_edge() {
    let mut crew = full();
    crew.flier.fault = |sensed| sensed.attitude = None;
    crew.pass(0.5);
    let word = crew.words("ATTITUDE FAIL")[0].middle();
    let edge = |at: Point| (at.y - word.y).abs() < 0.1;
    let black = crew
        .words("F")
        .into_iter()
        .filter(|mark| edge(mark.middle()));
    assert!(black.into_iter().all(|mark| mark.colour == Theme::BLACK));
    assert!(crew.words("F").iter().any(|mark| edge(mark.middle())));
}

#[test]
fn the_line_of_each_ten_degrees_is_bent_toward_the_horizon() {
    for (terrain, pitch) in PITCHES.into_iter().flat_map(|p| [(true, p), (false, p)]) {
        let lines = lines(&held(terrain, 0.0, pitch));
        let bent: Vec<_> = lines.iter().filter(|line| line.at.len() == 4).collect();
        // The closer plain scale shows the line of twenty as well.
        let count = if terrain { 1 } else { 2 };
        assert_eq!(bent.len(), count, "{terrain} {pitch}");
        for line in bent {
            let toward = line.at[0].y - line.at[1].y;
            // Nose up the horizon is below.
            assert!(
                f64::from(toward) * pitch > 0.0,
                "{terrain} {pitch}: {toward}"
            );
        }
        assert!(lines.iter().all(|line| [2, 4].contains(&line.at.len())));
    }
}

#[test]
fn the_pitch_scale_fades_toward_the_roll_scale_and_the_ball() {
    let mut seen = Vec::new();
    for step in 0..60_u8 {
        let crew = held(true, 0.0, f64::from(step) / 10.0);
        seen.extend(lines(&crew).iter().map(|line| (below(line), line.colour.a)));
    }
    let faint = |from: f32, to: f32| {
        let within = seen.iter().filter(|(below, _)| (from..to).contains(below));
        within.map(|(_, alpha)| *alpha).collect::<Vec<_>>()
    };
    assert!(faint(-91.0, 65.0).iter().all(|alpha| *alpha == 255));
    for (from, to) in [(-109.0, -93.0), (67.0, 85.0)] {
        let faint = faint(from, to);
        assert!(!faint.is_empty() && faint.iter().all(|alpha| (1..255).contains(alpha)));
    }
    assert!(faint(-200.0, -110.5).is_empty() && faint(86.5, 200.0).is_empty());
}

#[test]
fn the_aircraft_symbol_is_lit_from_above() {
    let crew = held(false, 0.0, 0.0);
    let centre = layout().centre;
    let filled = |across: f32, down: f32| {
        let place = pt(centre.x + across, centre.y + down);
        let mut painted = crew.painted();
        painted.retain(|mark| mark.shape == Shape::Filled && mark.covers(place));
        painted.pop().unwrap().colour
    };
    for side in [-1.0, 1.0] {
        assert_eq!(filled(side * 125.0, -2.5), Theme::YELLOW);
        let shaded = filled(side * 125.0, 2.5);
        assert!(shaded != Theme::YELLOW && shaded.r > shaded.b && shaded.g > shaded.b);
        assert_eq!(filled(side * 52.0, 29.0), shaded);
        assert_eq!(filled(side * 80.0, 29.0), Theme::YELLOW);
    }
}

#[test]
fn the_plain_scale_is_closer_and_numbers_each_ten() {
    let spacing = |crew: &Crew| {
        let mut places: Vec<f32> = lines(crew).iter().map(below).collect();
        places.sort_by(f32::total_cmp);
        let apart = places.windows(2).map(|pair| pair[1] - pair[0]);
        apart.fold(f32::MAX, f32::min)
    };
    let (plain, over) = (held(false, 0.0, 7.5), held(true, 0.0, 7.5));
    assert!(
        (spacing(&plain) - 2.5 * 6.3).abs() < 0.1,
        "{}",
        spacing(&plain)
    );
    assert!(
        (spacing(&over) - 2.5 * 14.6).abs() < 0.1,
        "{}",
        spacing(&over)
    );
    let near = |crew: &Crew, number: &str| {
        let scale = Rect::centred(layout().centre, 200.0, 220.0);
        let mut words = crew.words(number);
        words.retain(|word| scale.contains(word.middle()) && word.colour != Theme::BLACK);
        words.len()
    };
    assert_eq!([near(&over, "5"), near(&over, "10")], [2, 2]);
    assert_eq!(
        [near(&plain, "5"), near(&plain, "10"), near(&plain, "20")],
        [0, 2, 2]
    );
}

#[test]
fn the_bars_of_the_director_lie_at_their_pitch_on_either_scale() {
    for terrain in [true, false] {
        let mut crew = held(terrain, 0.0, 2.0);
        crew.flier.send(Command::Afcs(AfcsKey::Director));
        crew.pass(0.2);
        // The hands leave the pitch the director holds.
        hold_attitude(&mut crew, 0.0, 5.0);
        let asked = crew.flier.suite.afcs.commands.unwrap().pitch_deg;
        let pitch = crew.flier.suite.sensed.attitude.unwrap().pitch_deg;
        let mut bars =
            crew.painted_in(Rect::centred(layout().centre, 220.0, 230.0), Theme::MAGENTA);
        bars.retain(|mark| mark.at.len() == 4);
        let apex = bars[0].at[0].y - layout().centre.y;
        let scale = if terrain { 14.6 } else { 6.3 };
        let wanted = (pitch - asked) as f32 * scale;
        assert!((asked - pitch).abs() > 0.5, "the bars are off the symbol");
        assert!((apex - wanted).abs() < 0.3, "{terrain}: {apex} {wanted}");
    }
}

#[test]
fn red_chevrons_follow_each_other_to_straight_down() {
    for pitch in [-35.0, -60.0, -80.0] {
        let crew = held(false, 0.0, pitch);
        let round = Rect::centred(layout().centre, 60.0, 170.0);
        let mut legs = crew.painted_in(round, Theme::RED);
        legs.retain(|mark| mark.shape == Shape::Filled && mark.at.len() == 5);
        let tall = |leg: &Mark| {
            let down = leg.at.iter().map(|at| at.y);
            [
                down.clone().fold(f32::MAX, f32::min),
                down.fold(f32::MIN, f32::max),
            ]
        };
        legs.sort_by(|a, b| tall(a)[0].total_cmp(&tall(b)[0]));
        assert!(legs.len() >= 4, "{pitch}: {}", legs.len());
        // Where the legs of one end the tip of the next begins.
        for pair in legs.as_chunks::<2>().0.windows(2) {
            assert!((tall(&pair[0][0])[1] - tall(&pair[1][0])[0]).abs() < 0.1);
        }
    }
}

#[test]
fn the_plain_view_shows_nothing_of_what_is_outside() {
    // The flight path marker is the only ring there.
    let rings = |crew: &Crew| {
        let mut rings = crew.painted_in(layout().between_tapes(), Theme::GREEN);
        rings.retain(|mark| matches!(mark.shape, Shape::Ring(_)));
        rings.len()
    };
    assert_eq!(rings(&held(true, 0.0, 2.0)), 1);
    assert_eq!(rings(&held(false, 0.0, 2.0)), 0);
}
