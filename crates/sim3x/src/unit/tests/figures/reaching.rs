//! How the rings and lines are drawn that show where the aircraft can get to.

use sim_glass::{Point, Theme};

use sim3x_avionics::suite::settings::MapSetup;

use super::super::album::set_map;
use super::super::crew::Crew;
use super::super::drawn::{on_screen, projection};
use super::super::ink::{Ink, Line};
use super::super::painted::{Mark, Shape};
use crate::unit::state::RANGES_NM;

/// Shows the map with the range `nm`, set up by `change`.
fn mapped(nm: f64, change: impl Fn(&mut MapSetup)) -> Crew {
    let mut crew = Crew::aboard();
    set_map(&mut crew, change);
    crew.unit.state.map.range = RANGES_NM.iter().position(|range| *range == nm).unwrap();
    crew.pass(6.0);
    crew
}

fn here(crew: &Crew) -> Point {
    let fix = crew.flier.suite.sensed.gps.unwrap();
    on_screen(&projection(crew), fix.at)
}

fn apart(a: Point, b: Point) -> f32 {
    (a.x - b.x).hypot(a.y - b.y)
}

/// Whether a dark line `width` wide lies under `line`.
fn has_edge(ink: &Ink, line: &Line, width: f32) -> bool {
    let same = |other: &Line| (other.width - width).abs() < 0.01 && other.points == line.points;
    ink.lines_of(Theme::BLACK).any(same)
}

/// Page 144: the ring of the range is two pixels wide with a dark edge of one, that of the
/// reserve a dark line of three pixels with fine dashes in it.
#[test]
fn the_rings_of_the_fuel_have_the_lines_of_the_figure() {
    let crew = mapped(200.0, |map| {
        map.fuel_range = true;
        map.fuel_reserve_min = 45;
    });
    let ink = Ink::of(crew.frame());
    let rings: Vec<&Line> = ink
        .lines_of(Theme::GREEN)
        .filter(|line| line.points.len() > 20 && (line.width - 2.0).abs() < 0.01)
        .collect();
    let [ring] = rings[..] else {
        panic!("{}", rings.len());
    };
    assert!(has_edge(&ink, ring, 4.0));
    let round = ink.lines_of(Theme::BLACK);
    let round = round.filter(|line| line.points.len() > 20 && (line.width - 3.0).abs() < 0.01);
    assert_eq!(round.count(), 1);
    let dashes = ink.lines_of(Theme::GREEN);
    let dashes = dashes.filter(|line| line.points.len() == 2 && (line.width - 1.0).abs() < 0.01);
    let begin: Vec<Point> = dashes.map(|dash| dash.points[0]).collect();
    let steps = begin.windows(2).map(|two| apart(two[0], two[1]));
    let level = steps.filter(|step| (step - 9.0).abs() < 0.2).count();
    assert!(
        level > 20 && level * 2 > begin.len(),
        "{level} of {}",
        begin.len()
    );
}

/// Page 147: chevrons sixteen pixels apart lead from the aircraft, dark at their edges.
#[test]
fn the_chevrons_to_the_best_airport_are_those_of_the_figure() {
    let crew = mapped(0.5, |map| map.best_airport_line = true);
    let shapes = |shape: Shape, colour| {
        let marks = crew.painted_in(projection(&crew).rect, colour).into_iter();
        let marks = marks.filter(|mark| mark.shape == shape && mark.at.len() == 6);
        marks.collect::<Vec<Mark>>()
    };
    let chevrons = shapes(Shape::Filled, Theme::CYAN);
    assert!(chevrons.len() > 2);
    assert_eq!(shapes(Shape::Outline, Theme::BLACK).len(), chevrons.len());
    let from = here(&crew);
    for (step, chevron) in (0_u8..).zip(&chevrons) {
        let tip = apart(from, chevron.at[0]);
        assert!((tip - 27.0 - 16.0 * f32::from(step)).abs() < 0.5, "{tip}");
        let [upper, lower] = [chevron.at[1], chevron.at[5]];
        assert!((apart(upper, lower) - 8.8).abs() < 0.2);
    }
}

/// Page 147: the arc of the selected altitude lies about the aircraft, thirty degrees to each
/// side of its track, and the ring of the glide has the same line.
#[test]
fn the_arc_of_the_selected_altitude_reaches_as_far_as_in_the_figure() {
    let mut crew = mapped(3.0, |map| {
        map.altitude_arc = true;
        map.glide_ring = true;
    });
    crew.flier.fault = |sensed| {
        if let Some(air) = &mut sensed.air {
            air.vs_fpm = 500.0;
        }
    };
    crew.pass(0.5);
    let altitude = crew.flier.suite.flight.altitude_ft.unwrap();
    crew.flier.suite.selections.altitude_ft = Some(altitude + 1_000.0);
    crew.pass(0.5);
    let ink = Ink::of(crew.frame());
    let cyan: Vec<&Line> = ink
        .lines_of(Theme::CYAN)
        .filter(|line| line.points.len() > 15 && (line.width - 2.0).abs() < 0.01)
        .collect();
    assert!(cyan.len() > 1 && cyan.iter().all(|line| has_edge(&ink, line, 4.0)));
    let arc = cyan.iter().find(|line| line.points.len() == 21).unwrap();
    let from = here(&crew);
    let [first, last] = [arc.points[0], arc.points[20]];
    // A chord of sixty degrees is as long as the radius.
    let radius = apart(from, first);
    assert!((apart(first, last) / radius - 1.0).abs() < 0.01);
}
