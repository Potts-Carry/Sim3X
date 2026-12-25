//! Where the strip along the foot of a map has what stands on it.

use sim_glass::{Rect, Rgba8, Theme, pt};

use sim3x_avionics::demo::FIELD;

use super::super::album::show_page;
use super::super::crew::Crew;
use super::super::drawn::projection;
use super::super::maps::pointing::{feature, look_near, touch};
use super::super::painted::Shape;
use super::{assert_near, from, placed};
use crate::unit::act::{Act, MapAct, Page, PointFor};

/// The colours of the arrows in `strip`, the map beneath it left out.
fn arrows(crew: &Crew, strip: Rect) -> Vec<Rgba8> {
    let painted = crew.painted();
    let ground = painted.iter().rposition(|mark| {
        mark.shape == Shape::Filled
            && mark.at.len() == 4
            && mark.at.first() == Some(&pt(strip.x, strip.y))
            && mark.middle() == strip.centre()
    });
    let over = painted.iter().skip(ground.unwrap());
    let arrows = over.filter(|mark| {
        mark.shape == Shape::Filled && mark.at.len() == 3 && strip.contains(mark.middle())
    });
    arrows.map(|mark| mark.colour).collect()
}

/// Page 148: a map of 560 pixels has the way there beneath the name of the waypoint, which
/// is not told what it is.
#[test]
fn the_strip_of_the_map_lies_as_in_the_figure() {
    let mut crew = Crew::aboard();
    show_page(&mut crew, Page::Map);
    look_near(&mut crew, FIELD);
    touch(&mut crew, FIELD);
    assert_eq!(feature(&crew), ["", "KTST"]);
    let map = projection(&crew).rect;
    let strip = map.split_bottom(93.0).1;
    let look = |act: &Act| matches!(act, Act::Take(PointFor::Look, _));
    // Between the two arrows.
    let name = placed(&crew, strip, look);
    assert_near("name", name, [71.0, 4.0, 226.5, 67.0]);
    let mut hits = crew.unit.hits.iter().rev();
    let place = hits.find(|hit| strip.contains(hit.rect.centre()) && !look(&hit.action));
    let place = from(strip, place.unwrap().rect);
    assert_near("place", place, [377.0, 4.0, 179.0, 85.0]);
    // The space over the field is there as well, so there is something to turn to.
    assert_eq!(arrows(&crew, strip), [Theme::GREEN; 2]);
    assert!(crew.offers(|act| matches!(act, Act::Map(MapAct::TurnFeature(_)))));
    let marks = crew.painted();
    let time = marks.iter().find_map(|mark| match &mark.shape {
        // The clock beneath the page has hours, minutes and seconds as well.
        Shape::Word(word) if word.matches(':').count() == 2 && strip.contains(mark.at[0]) => {
            Some(mark.at[0])
        }
        _ => None,
    });
    let time = time.unwrap();
    assert_near(
        "time",
        [time.x - strip.x, strip.bottom() - time.y, 0.0, 0.0],
        [360.0, 10.5, 0.0, 0.0],
    );
}

/// An arrow is green while it leads to something, as on page 142, and grey beside the only
/// thing there, as on page 148.
#[test]
fn an_arrow_of_the_strip_that_leads_nowhere_is_grey() {
    let mut crew = Crew::aboard();
    show_page(&mut crew, Page::Map);
    look_near(&mut crew, FIELD);
    let empty = projection(&crew).rect.centre();
    crew.finger(&[pt(empty.x + 200.0, empty.y - 210.0)]);
    let strip = projection(&crew).rect.split_bottom(93.0).1;
    assert_eq!(arrows(&crew, strip), [Rgba8::rgb(118, 121, 124); 2]);
    assert!(!crew.offers(|act| matches!(act, Act::Map(MapAct::TurnFeature(_)))));
}
