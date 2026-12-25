//! What stands at the foot of a map: the scale and the ages of the weather keep clear of
//! the strips that come up there.

use sim_glass::{Rect, Theme};

use super::super::album::show_page;
use super::super::crew::Crew;
use super::super::drawn::projection;
use super::super::ink::Ink;
use crate::unit::Key;
use crate::unit::act::{Act, DraftAct, MapAct, Page, PointFor};

/// Where the strips that cover the foot of the map begin; its foot where there are none.
fn covered(crew: &Crew) -> f32 {
    let map = projection(crew).rect;
    let strips = crew.unit.hits.iter().filter(|hit| {
        hit.action == Act::Nothing
            && (hit.rect.w - map.w).abs() < 1.0
            && (hit.rect.bottom() - map.bottom()).abs() < 1.0
    });
    let tops = strips.map(|hit| hit.rect.y);
    tops.fold(map.bottom(), f32::min)
}

/// The foot of the scale bar, whose number stands on it.
fn scale(crew: &Crew) -> f32 {
    let map = projection(crew);
    let ink = Ink::of(crew.frame());
    let bar = ink.lines_of(Theme::WHITE).find(|line| {
        let ends = line.points.len() == 4 && line.points[1].y == line.points[2].y;
        ends && (line.points[3].x - (map.rect.right() - 9.0)).abs() < 0.1
    });
    let bar = bar.expect("a scale bar at the right");
    let [left, right] = [bar.points[0].x, bar.points[3].x];
    let foot = bar.points[1].y;
    let over = Rect::new(left - 12.0, foot - 24.0, right - left + 12.0, 20.0);
    let number = |text: &str| text.parse::<f64>().is_ok();
    let numbers = ink.words_in(over).filter(|word| number(&word.text));
    assert!(numbers.count() > 0, "no number over the bar");
    foot
}

fn point(crew: &mut Crew) {
    crew.tap(&Act::Map(MapAct::Look));
}

fn measure(crew: &mut Crew) {
    crew.unit.state.map.act(MapAct::Measure);
    crew.look();
}

fn pick(crew: &mut Crew) {
    let suite = crew.flier.suite.clone();
    crew.unit.state.pick(PointFor::Location, &suite);
    crew.look();
}

#[test]
fn the_scale_stands_on_the_strip_while_something_is_looked_at() {
    let pages = [
        Page::Map,
        Page::Charts,
        Page::Waypoint,
        Page::Plan,
        Page::Weather,
        Page::Terrain,
    ];
    let begun = |begin: fn(&mut Crew)| pages.map(|page| (page, begin));
    let mut states = vec![(Page::Map, pick as fn(&mut Crew))];
    states.extend(begun(point));
    states.extend(begun(measure));
    for (page, begin) in states {
        let mut crew = Crew::aboard();
        show_page(&mut crew, page);
        let map = projection(&crew).rect;
        assert!((covered(&crew) - map.bottom()).abs() < 1.0, "{page:?}");
        assert!(scale(&crew) > map.bottom() - 12.0, "{page:?}");
        begin(&mut crew);
        let strip = covered(&crew);
        assert!(strip < projection(&crew).rect.bottom() - 60.0, "{page:?}");
        let foot = scale(&crew);
        assert!(
            foot < strip && foot > strip - 12.0,
            "{page:?}: {foot} on {strip}"
        );
    }
}

#[test]
fn the_scale_stands_on_the_map_a_plan_is_changed_on() {
    let mut crew = Crew::aboard();
    crew.on_own_plan();
    show_page(&mut crew, Page::Plan);
    crew.key(Key::Menu);
    crew.tap(&Act::Draft(DraftAct::Begin));
    assert!(crew.offers(|act| *act == Act::Draft(DraftAct::Touch)));
    assert!(scale(&crew) > projection(&crew).rect.bottom() - 12.0);
}

#[test]
fn the_ages_of_the_weather_leave_the_button_of_the_reference_free() {
    for page in [Page::Map, Page::Weather] {
        let mut crew = Crew::aboard();
        show_page(&mut crew, page);
        measure(&mut crew);
        let mut hits = crew.unit.hits.iter();
        let button = hits
            .find(|hit| matches!(hit.action, Act::Map(MapAct::Reference(_))))
            .map(|hit| hit.rect)
            .expect("a button that sets the reference");
        let ink = Ink::of(crew.frame());
        let ages = ink
            .words
            .iter()
            .filter(|word| word.text.starts_with("FIS-B"));
        let below: Vec<f32> = ages.map(|word| word.at.y).collect();
        assert!(!below.is_empty(), "{page:?}: no ages");
        let last = ink.words.iter().filter(|word| word.text.ends_with(" min"));
        let lowest = last.fold(0.0_f32, |low, word| low.max(word.at.y));
        assert!(lowest < button.y, "{page:?}: {lowest} over {}", button.y);
    }
}
