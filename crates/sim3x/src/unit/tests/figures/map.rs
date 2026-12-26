//! What is lit and measured on the map.

use sim_glass::{Point, Rect, Theme, pt};

use sim3x_avionics::demo::FIELD;
use sim3x_avionics::earth::LatLon;
use sim3x_avionics::navdata::NavDb;

use super::super::album::show_page;
use super::super::crew::Crew;
use super::super::drawn::{on_screen, projection};
use super::super::ink::{Ink, Line};
use super::assert_near;
use crate::unit::act::{MapAct, Page, Tabs};

/// Place of the reports of pilots in the column of the weather.
const PILOT_REPORTS: usize = 10;

fn apart(a: Point, b: Point) -> f32 {
    (a.x - b.x).hypot(a.y - b.y)
}

/// Pages 142, 148 and 205: twenty pixels to a line and two besides, close about the words;
/// eighteen over the pointer, or as far as the white disc of an airport needs.
#[test]
fn what_is_lit_has_the_disc_and_the_box_of_the_figures() {
    let mut crew = Crew::aboard();
    show_page(&mut crew, Page::Map);
    let field = crew.flier.world.named("KTST", FIELD).remove(0);
    crew.unit.state.map.act(MapAct::Go(field.at));
    crew.unit.state.map.cursor = Some(field.at);
    crew.pass(0.5);
    let at = on_screen(&projection(&crew), field.at);
    let ink = Ink::of(crew.frame());
    let radii: Vec<f32> = ink
        .fills
        .iter()
        .filter(|fill| fill.corners == 0 && apart(fill.at, at) < 0.5 && fill.over.w > 36.0)
        .map(|fill| fill.over.w / 2.0)
        .collect();
    let [edge, disc] = radii[..] else {
        panic!("{radii:?}");
    };
    assert!((edge - 23.9).abs() < 0.01 && (disc - 21.9).abs() < 0.01);
    let over = Rect::centred(pt(at.x, at.y - 60.0), 400.0, 100.0);
    let plate = ink.fills.iter().rev();
    let plate = plate.filter(|fill| fill.colour == Theme::WHITE && fill.over.w > 60.0);
    let plate = plate.map(|fill| fill.over).find(|plate| {
        let named = ink.words_in(*plate).any(|word| word.text == *field.ident);
        named && over.contains(plate.centre())
    });
    let plate = plate.unwrap();
    let lines: Vec<_> = ink
        .words_in(plate)
        .filter(|word| word.colour == Theme::BLACK)
        .collect();
    assert!(lines.len() > 1);
    // The field sells fuel, whose sign has a line of its own.
    let tall = (lines.len() + 1) as f32 * 20.0 + 2.0;
    let place = [plate.centre().x - at.x, at.y - plate.bottom(), plate.h, 0.0];
    assert_near("box", place, [0.0, 23.9, tall, 0.0]);
    let spacing = lines[1].at.y - lines[0].at.y;
    assert!((spacing - 20.0).abs() < 0.01, "{spacing}");
    // A bare place has the pointer itself, pages 211 and 212: a disc with a dot, and the box
    // close over it.
    let bare = pt(at.x - 150.0, at.y + 120.0);
    let [lat, lon] = projection(&crew).unproject(bare);
    crew.unit.state.map.cursor = Some(LatLon::new(lat, lon));
    crew.look();
    let ink = Ink::of(crew.frame());
    let there = ink.fills.iter().filter(|fill| apart(fill.at, bare) < 0.5);
    let sizes: Vec<[f32; 2]> = there.map(|fill| [fill.over.w, fill.over.h]).collect();
    let figure = [26.8, 22.8, 5.0];
    assert_eq!(sizes.len(), figure.len(), "{sizes:?}");
    for (size, figure) in sizes.iter().zip(figure) {
        assert!(
            size.iter().all(|side| (side - figure).abs() < 0.1),
            "{sizes:?}"
        );
    }
}

/// Page 209: a pilot's report stands on a disc of 24 pixels of radius, on which its sign lies
/// without the black ground it has on the map.
#[test]
fn a_pilots_report_that_is_lit_stands_on_the_disc_of_the_figure() {
    let mut crew = Crew::aboard();
    show_page(&mut crew, Page::Weather);
    crew.unit.state.tabs.insert(Tabs::Weather, PILOT_REPORTS);
    crew.pass(0.5);
    let weather = crew.flier.suite.sensed.weather.as_ref().unwrap();
    let report = weather.pilot_reports[4].at;
    crew.unit.state.map.act(MapAct::Go(report));
    crew.look();
    let discs = |crew: &Crew| {
        let at = on_screen(&projection(crew), report);
        let ink = Ink::of(crew.frame());
        let there = ink.fills.iter().filter(|fill| apart(fill.at, at) < 0.5);
        let sizes = there.map(|fill| (fill.colour, (fill.over.w / 2.0).round()));
        sizes.collect::<Vec<_>>()
    };
    let ground = (Theme::BLACK, 14.0);
    assert!(discs(&crew).contains(&ground), "{:?}", discs(&crew));
    crew.unit.state.map.cursor = Some(report);
    crew.look();
    let found = discs(&crew);
    let last = found.iter().rposition(|disc| *disc == ground);
    let white = found.iter().position(|disc| *disc == (Theme::WHITE, 24.0));
    assert!(white.is_some() && last < white, "{found:?}");
}

/// Page 148: the line to the reference is dark and white by turns, four pixels each, and the
/// place of the pointer is lettered white.
#[test]
fn the_line_of_a_measured_distance_is_that_of_the_figure() {
    let mut crew = Crew::aboard();
    show_page(&mut crew, Page::Map);
    let far = FIELD.moved(60.0, 7.0);
    crew.unit.state.map.act(MapAct::Go(FIELD));
    crew.unit.state.map.cursor = Some(far);
    crew.pass(0.5);
    let placed = |crew: &Crew| {
        let map = projection(crew).rect;
        let foot = Rect::new(map.right() - 190.0, map.bottom() - 90.0, 190.0, 90.0);
        let ink = Ink::of(crew.frame());
        let word = ink.words_in(foot).find(|word| word.text.contains("MSL"));
        word.unwrap().colour
    };
    assert_eq!(placed(&crew), Theme::CYAN);
    crew.unit.state.map.act(MapAct::Measure);
    crew.unit.state.map.act(MapAct::Reference(FIELD));
    crew.unit.state.map.cursor = Some(far);
    crew.look();
    assert_eq!(placed(&crew), Theme::WHITE);
    let ink = Ink::of(crew.frame());
    let from = on_screen(&projection(&crew), FIELD);
    let begins = |line: &&Line| apart(line.points[0], from) < 0.5;
    assert!(
        ink.lines_of(Theme::BLACK)
            .any(|line| (line.width - 4.0).abs() < 0.01 && begins(&line))
    );
    let white: Vec<&Line> = ink
        .lines_of(Theme::WHITE)
        .filter(|line| line.points.len() == 2 && (line.width - 2.0).abs() < 0.01)
        .collect();
    let steps = white
        .windows(2)
        .map(|two| apart(two[0].points[0], two[1].points[0]));
    let steps: Vec<f32> = steps.collect();
    let even = steps.iter().filter(|step| (*step - 8.0).abs() < 0.05);
    assert!(even.count() > 10, "{steps:?}");
}
