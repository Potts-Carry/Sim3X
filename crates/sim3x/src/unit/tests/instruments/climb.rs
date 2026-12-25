//! The scale of the vertical speed beside the altitude tape.

use sim_glass::{Rect, Rgba8, Theme};

use super::super::painted::{Mark, Shape};
use super::{Crew, full, layout, layout_of};
use crate::unit::pfd::Layout;

/// The aircraft climbs 900 feet a minute.
fn climb(crew: &mut Crew) {
    crew.flier.fault = |sensed| {
        if let Some(air) = &mut sensed.air {
            air.vs_fpm = 900.0;
        }
    };
    crew.pass(0.3);
}

/// It descends as fast.
fn descend(crew: &mut Crew) {
    crew.flier.fault = |sensed| {
        if let Some(air) = &mut sensed.air {
            air.vs_fpm = -900.0;
        }
    };
    crew.pass(0.3);
}

fn level(crew: &mut Crew) {
    crew.flier.fault = |sensed| {
        if let Some(air) = &mut sensed.air {
            air.vs_fpm = 0.0;
        }
    };
    crew.pass(0.3);
}

/// What is painted in `colour` wholly on the scale of `at`, from the line to the right.
fn on_the_scale(crew: &Crew, at: &Layout, colour: Rgba8) -> Vec<Mark> {
    let middle = at.centre.y;
    let scale = Rect::new(at.vertical.x - 0.1, middle - 128.0, 24.0, 256.0);
    let mut marks = crew.painted_in(scale, colour);
    marks.retain(|mark| mark.at.iter().all(|corner| scale.contains(*corner)));
    marks
}

/// How far below rest the speed is pointed at: beside a page by the one white triangle on the
/// scale, on the full screen by the one black plate that begins there.
fn pointed(crew: &Crew, at: &Layout) -> f32 {
    let (colour, corners) = if at.wide {
        (Theme::BLACK, 5)
    } else {
        (Theme::WHITE, 3)
    };
    let right = Rect::new(at.vertical.x, at.centre.y - 140.0, 70.0, 280.0);
    let mut marks = crew.painted_in(right, colour);
    marks.retain(|mark| {
        let within = mark.at.iter().all(|corner| right.contains(*corner));
        mark.shape == Shape::Filled && mark.at.len() == corners && within
    });
    let [pointer] = <[Mark; 1]>::try_from(marks).unwrap();
    pointer.at[0].y - at.centre.y
}

/// The figures right of the line of the scale, `text` among them.
fn figures(crew: &Crew, at: &Layout, text: &str) -> usize {
    let right = Rect::new(at.vertical.x, at.centre.y - 140.0, 70.0, 280.0);
    let words = crew.words(text).into_iter();
    words.filter(|word| right.contains(word.at[0])).count()
}

#[test]
fn beside_a_page_the_vertical_speed_is_an_arrow_without_a_figure() {
    let mut crew = Crew::aboard();
    let at = layout_of(&crew, true);
    climb(&mut crew);
    assert!((-85.0..-70.0).contains(&pointed(&crew, &at)));
    assert_eq!(figures(&crew, &at, "900"), 0);
}

#[test]
fn the_full_screen_has_a_plate_for_the_vertical_speed_that_is_empty_at_rest() {
    let (mut crew, at) = (full(), layout());
    climb(&mut crew);
    assert!((-85.0..-70.0).contains(&pointed(&crew, &at)));
    assert_eq!(figures(&crew, &at, "900"), 1);
    descend(&mut crew);
    assert_eq!(figures(&crew, &at, "-900"), 1);
    level(&mut crew);
    assert!(pointed(&crew, &at).abs() < 0.1);
    assert_eq!(figures(&crew, &at, "0"), 0);
}

#[test]
fn the_marks_of_the_vertical_speed_stand_right_of_its_line_and_stay() {
    let mut crew = full();
    let at = layout();
    let marks = |crew: &Crew| {
        let mut marks = on_the_scale(crew, &at, Theme::WHITE);
        // The arrow is the only one that moves.
        marks.retain(|mark| mark.at.len() != 3 && !matches!(mark.shape, Shape::Word(_)));
        marks
    };
    climb(&mut crew);
    let climbing = marks(&crew);
    // The line, ten marks to a thousand and two beyond on either side, and the open mark
    // at rest that takes the arrow in.
    assert_eq!(climbing.len(), 1 + 2 * 12 + 2);
    let lines = |marks: &[Mark]| {
        let mut lines = marks.to_vec();
        lines.retain(|mark| mark.shape != Shape::Filled);
        lines
    };
    let rest = lines(&climbing);
    assert_eq!(rest.len(), 2);
    for side in &rest {
        assert!((side.at[0].y - at.centre.y).abs() < 0.1, "{side:?}");
    }
    descend(&mut crew);
    let ys = |marks: &[Mark]| marks.iter().map(|mark| mark.at.clone()).collect::<Vec<_>>();
    assert_eq!(ys(&climbing), ys(&marks(&crew)));
}

#[test]
fn a_bar_leads_from_rest_to_the_arrow_of_the_vertical_speed() {
    let mut crew = full();
    let at = layout();
    let bar = |crew: &Crew| {
        let mut marks = on_the_scale(crew, &at, Theme::MAGENTA);
        marks.retain(|mark| mark.shape == Shape::Filled);
        let ys = marks.iter().flat_map(|mark| &mark.at);
        let ys: Vec<f32> = ys.map(|corner| corner.y - at.centre.y).collect();
        let reach = |pick: fn(f32, f32) -> f32| ys.iter().copied().reduce(pick);
        reach(f32::min).zip(reach(f32::max))
    };
    climb(&mut crew);
    let (top, foot) = bar(&crew).unwrap();
    assert!((top - pointed(&crew, &at)).abs() < 8.0 && (-14.0..0.0).contains(&foot));
    descend(&mut crew);
    let (top, foot) = bar(&crew).unwrap();
    assert!((foot - pointed(&crew, &at)).abs() < 8.0 && (0.0..14.0).contains(&top));
    // In level flight the pointer covers its place.
    level(&mut crew);
    assert_eq!(bar(&crew), None);
}
