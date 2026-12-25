//! Where the pages of the terrain and of the traffic have what they show.

use sim_glass::{Rect, Theme, pt};

use super::super::album::show_page;
use super::super::crew::Crew;
use super::super::drawn::projection;
use super::super::ink::{Fill, Ink};
use super::super::painted::Shape;
use super::{assert_near, from};
use crate::unit::act::Page;
use crate::unit::screen;

/// The only filled shape within `area` that `wanted` accepts.
fn filled(crew: &Crew, area: Rect, wanted: impl Fn(&Fill) -> bool) -> Rect {
    let mut fills = Ink::of(crew.frame()).fills;
    fills.retain(|fill| area.contains(fill.at) && wanted(fill));
    let [fill] = &fills[..] else {
        panic!("{fills:?}");
    };
    fill.over
}

/// Page 218: the map above and the ground seen from the side beneath it are equally high, and
/// the scale stands at the left edge, thirty pixels above the foot of the map.
#[test]
fn the_ground_seen_from_the_side_has_half_of_the_page() {
    let mut crew = Crew::aboard();
    show_page(&mut crew, Page::Terrain);
    let page = Rect::new(720.0, 60.0, 560.0, 652.0);
    let map = projection(&crew).rect;
    assert_near("map", from(page, map), [0.0, 0.0, 560.0, 328.0]);
    let beside = Rect::new(map.x, map.bottom() - 90.0, 71.0, 90.0);
    let red = filled(&crew, beside, |fill| fill.colour == Theme::RED);
    assert_near("red", from(map, red), [54.0, 253.0, 17.0, 16.0]);
    let edge = Rect::new(page.x, map.bottom() - 1.0, page.w, 3.0);
    let edge = filled(&crew, edge, |fill| fill.over.w > 500.0 && fill.over.h < 3.0);
    assert_near("edge", from(page, edge), [0.0, 328.0, 560.0, 1.0]);
}

/// The aircraft stands in the middle of the heights at the left, whatever its own is.
#[test]
fn the_ground_seen_from_the_side_is_measured_from_the_aircraft() {
    let mut crew = Crew::aboard();
    show_page(&mut crew, Page::Terrain);
    // Five nautical miles, as in the figure.
    crew.unit.state.map.zoom(-1);
    for (altitude_ft, lowest, highest) in [(5_000.0, "2000", "8000"), (9_000.0, "6000", "12000")] {
        crew.flier.altitude_ft = altitude_ft;
        crew.pass(0.5);
        assert!((crew.unit.state.map.scale_nm() - 5.0).abs() < 1e-9);
        let side = Rect::new(720.0, 388.0, 560.0, 324.0);
        let own = filled(&crew, side, |fill| {
            fill.colour == Theme::WHITE && fill.corners == 3
        });
        assert_near("aircraft", from(side, own), [65.0, 146.0, 16.0, 10.0]);
        let ink = Ink::of(crew.frame());
        let height = |text: &str| {
            let mut words = ink.words_in(side).filter(|word| word.text == text);
            words.next().unwrap().at
        };
        let [low, high] = [lowest, highest].map(height);
        assert_near(
            "heights",
            [low.x - side.x, high.y - side.y, low.y - high.y, 0.0],
            [51.0, 9.0, 284.0, 0.0],
        );
    }
}

/// Page 237: the outer ring, with what it stands for beside it, and the aircraft.
#[test]
fn the_rings_leave_room_for_what_they_stand_for() {
    let mut crew = Crew::aboard();
    show_page(&mut crew, Page::Traffic);
    let page = screen::panes(&crew.flier.suite, true).page.unwrap();
    let marks = crew.painted_in(page, Theme::WHITE);
    let quarters = marks
        .iter()
        .filter(|mark| mark.shape == Shape::Filled && mark.at.len() == 4);
    let quarters: Vec<_> = quarters.map(|mark| mark.middle()).collect();
    let centre = pt(page.centre().x, page.y + 308.5);
    for (x, y) in [(0.0, -215.0), (215.0, 0.0), (0.0, 215.0), (-215.0, 0.0)] {
        let at = pt(centre.x + x, centre.y + y);
        let mut off = quarters
            .iter()
            .map(|mark| (mark.x - at.x).hypot(mark.y - at.y));
        assert!(off.any(|off| off <= 1.0), "{at:?} of {quarters:?}");
    }
    let own = filled(&crew, Rect::centred(centre, 9.0, 9.0), |fill| {
        fill.corners > 12
    });
    let around = Rect::centred(centre, 42.0, 42.0);
    assert_near("aircraft", from(around, own), [0.0, 3.4, 42.0, 35.7]);
    let beside = Rect::new(centre.x + 168.0, centre.y - 191.0, 36.0, 21.0);
    let plate = filled(&crew, beside, |fill| fill.colour == Theme::BLACK);
    let corner = [plate.x - centre.x, plate.bottom() - centre.y];
    assert_near(
        "range",
        [corner[0], corner[1], plate.h, 0.0],
        [170.5, -170.5, 19.0, 0.0],
    );
}
