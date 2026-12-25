//! The map while the satellites give no position.

use sim_glass::{Theme, pt};

use super::super::album::{set_map, show_page};
use super::super::crew::Crew;
use super::super::drawn::{on_screen, projection};
use super::super::ink::Ink;
use super::super::painted::{Mark, Shape};
use crate::unit::act::{Act, MapAct, Page};
use sim3x_avionics::suite::settings::MapOrientation;

/// A crew that loses the satellites on `page`.
fn losing(page: Page) -> Crew {
    let mut crew = Crew::aboard();
    set_map(&mut crew, |map| map.orientation = MapOrientation::TrackUp);
    show_page(&mut crew, page);
    crew.pass(2.0);
    crew.flier.gps = false;
    crew
}

#[test]
fn a_map_stays_where_the_aircraft_was_last_known_to_be_and_crosses_it_out() {
    for page in [Page::Map, Page::Charts, Page::Terrain, Page::Weather] {
        let mut crew = losing(page);
        let last = crew.flier.suite.sensed.gps.unwrap().at;
        let before = projection(&crew);
        assert!(!Ink::of(crew.frame()).says(before.rect, "GPS"), "{page:?}");
        crew.pass(20.0);
        let map = projection(&crew);
        assert_eq!(map, before, "{page:?}");
        let ink = Ink::of(crew.frame());
        let at = on_screen(&map, last);
        let word = ink
            .words_in(map.rect)
            .find(|word| word.text == "GPS" && word.colour == Theme::YELLOW)
            .unwrap();
        assert!((word.at.x - at.x).hypot(word.at.y - at.y) < 1.0, "{page:?}");
        // Two red lines meet over the aircraft.
        let over = ink.lines_of(Theme::RED).filter(|line| {
            let [a, b] = [line.points[0], line.points[1]];
            let middle = pt((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
            (middle.x - at.x).hypot(middle.y - at.y) < 1.0
        });
        assert_eq!(over.count(), 2, "{page:?}");
    }
}

#[test]
fn a_map_without_satellites_can_still_be_moved_and_follows_again_with_them() {
    let mut crew = losing(Page::Map);
    crew.pass(5.0);
    let range = crew.unit.state.map.range_nm();
    crew.tap(&Act::Map(MapAct::Zoom(1)));
    assert!(crew.unit.state.map.range_nm() < range);
    crew.flier.gps = true;
    crew.pass(5.0);
    let here = crew.flier.suite.sensed.gps.unwrap().at;
    let map = projection(&crew);
    let at = on_screen(&map, here);
    assert!((at.x - map.rect.centre().x).abs() < 1.0, "{at:?}");
    assert!(!Ink::of(crew.frame()).says(map.rect, "GPS"));
}

#[test]
fn the_terrain_page_is_crossed_out_without_a_height() {
    let whole = |crew: &Crew| {
        let rect = projection(crew).rect;
        let ink = Ink::of(crew.frame());
        let lines = ink.lines_of(Theme::RED);
        let from_corner = lines.filter(|line| {
            let [a, b] = [line.points[0], line.points[1]];
            // The ends keep off the corners.
            let [wide, high] = [rect.w - 25.2, rect.h - 25.2];
            ((a.x - b.x).abs() - wide).abs() < 1.0 && ((a.y - b.y).abs() - high).abs() < 1.0
        });
        from_corner.count()
    };
    let mut crew = losing(Page::Terrain);
    assert_eq!(whole(&crew), 0);
    crew.pass(5.0);
    assert_eq!(whole(&crew), 2);
    // As the guide's figure on p. 391 has it, the scale has no cross of its own here and the
    // keys lie over that of the page.
    let marks = crew.painted();
    let pane = projection(&crew).rect;
    let line = |mark: &Mark| {
        mark.colour == Theme::RED && mark.shape == Shape::Stroke && pane.contains(mark.middle())
    };
    let crosses: Vec<_> = (0..marks.len()).filter(|at| line(&marks[*at])).collect();
    // The other two lie over the aircraft.
    let at_scale = |at: &&usize| marks[**at].middle().x < pane.x + 80.0;
    assert_eq!(
        (crosses.len(), crosses.iter().filter(at_scale).count()),
        (4, 0)
    );
    let key = crew
        .place(|act| matches!(act, Act::Map(MapAct::Zoom(1))))
        .unwrap();
    let over = marks
        .iter()
        .skip(crosses[3])
        .any(|mark| matches!(mark.shape, Shape::Disc(_)) && mark.covers(key));
    assert!(over);
}
