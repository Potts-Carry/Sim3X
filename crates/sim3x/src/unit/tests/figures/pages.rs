//! Where the pages have what stands on them.

use sim_glass::{Point, Rect, Theme};

use sim3x_avionics::suite::settings::MapOrientation;

use super::super::album::{set_map, show, show_page};
use super::super::crew::Crew;
use super::super::drawn::projection;
use super::super::painted::{Mark, Shape};
use super::{assert_near, button, from, placed, window, window_above};
use crate::unit::act::{Act, MapAct, Page, PointFor, Tabs, WeatherChoice};
use crate::unit::popup;
/// How far the corners of `mark` reach.
fn reach(mark: &Mark) -> Rect {
    let over = |of: fn(&Point) -> f32| {
        let places = mark.at.iter().map(of);
        [
            places.clone().fold(f32::MAX, f32::min),
            places.fold(f32::MIN, f32::max),
        ]
    };
    let ([left, right], [top, bottom]) = (over(|at| at.x), over(|at| at.y));
    Rect::new(left, top, right - left, bottom - top)
}

/// Pages 138 and 263: the arrow to north stands on a disc while north is up, and by itself
/// on a map that is turned.
#[test]
fn the_arrow_to_north_lies_as_in_the_figure() {
    for orientation in [MapOrientation::NorthUp, MapOrientation::TrackUp] {
        let mut crew = Crew::aboard();
        set_map(&mut crew, |map| map.orientation = orientation);
        crew.pass(0.5);
        let map = projection(&crew);
        let marks = crew.painted();
        let disc = marks
            .iter()
            .find_map(|mark| match (&mark.shape, &mark.at[..]) {
                (Shape::Disc(radius), [at]) if (radius - 34.0).abs() <= 1.0 => Some(*at),
                _ => None,
            });
        if orientation == MapOrientation::TrackUp {
            assert_eq!(disc, None);
            continue;
        }
        let disc = disc.unwrap();
        let place = Rect::centred(disc, 68.0, 68.0);
        assert_near("disc", from(map.rect, place), [4.0, 3.5, 68.0, 68.0]);
        let mut arrows = marks.iter().filter(|mark| {
            let near = |at: &Point| place.contains(*at);
            mark.shape == Shape::Filled && mark.at.len() >= 4 && mark.at.iter().all(near)
        });
        let arrow = arrows.next().unwrap();
        // The dark edge is 3 pixels wide, half of it outside of these corners.
        assert_near(
            "arrow",
            from(map.rect, reach(arrow)),
            [22.0, 7.5, 32.0, 49.0],
        );
    }
}

/// Pages 138, 153, 169, 197 and 218: the arrow to north is a button of the map page. The
/// other pages have it, without its disc, only while their maps are turned.
#[test]
fn the_arrow_to_north_is_on_every_map_that_is_turned() {
    let pages = [
        Page::Map,
        Page::Terrain,
        Page::Waypoint,
        Page::Plan,
        Page::Weather,
    ];
    for orientation in [MapOrientation::NorthUp, MapOrientation::TrackUp] {
        let mut crew = Crew::aboard();
        set_map(&mut crew, |map| map.orientation = orientation);
        for page in pages {
            show_page(&mut crew, page);
            let on_map = page == Page::Map;
            let turns = |act: &Act| *act == Act::Map(MapAct::ToggleNorth);
            assert_eq!(crew.offers(turns), on_map, "{page:?}");
            let map = projection(&crew);
            let is_turned = map.up_true_deg != 0.0;
            assert_eq!(
                is_turned,
                orientation == MapOrientation::TrackUp,
                "{page:?}"
            );
            let corner = Rect::new(map.rect.x, map.rect.y, 76.0, 76.0);
            let mut letters = crew.words("N").into_iter().map(|mark| mark.at[0]);
            let there = letters.any(|at| corner.contains(at));
            assert_eq!(there, on_map || is_turned, "{page:?} {orientation:?}");
        }
    }
}

/// Page 360: the map of a flight stands in a window, with the lines of its facts beneath; its
/// path is white and black by turns, with a pin at each end.
#[test]
fn the_map_of_a_flight_lies_as_in_the_figure() {
    let mut crew = Crew::aboard();
    show(&mut crew, "50-flight-map");
    let area = popup::area(&crew.flier.suite);
    let map = crew.frame().maps().last().unwrap().rect;
    assert_near("map", from(area, map), [10.0, 36.0, 540.0, 551.0]);
    for (name, x, y) in [
        ("Date", 10.0, 602.0),
        ("Distance", 10.0, 668.0),
        ("To", 289.0, 624.0),
    ] {
        let words = crew.words(name);
        let at = words.iter().map(|word| word.at[0]);
        let from_corner: Vec<_> = at.map(|at| [at.x - area.x, at.y - area.y]).collect();
        let near = |[a, b]: &[f32; 2]| (a - x).abs() <= 1.0 && (b - y).abs() <= 1.0;
        assert!(from_corner.iter().any(near), "{name}: {from_corner:?}");
    }

    let marks = crew.painted();
    let white = |mark: &&Mark| {
        let short = [reach(mark).w, reach(mark).h]
            .iter()
            .all(|side| *side < 2.0);
        mark.shape == Shape::Stroke && mark.colour == Theme::WHITE && mark.at.len() == 2 && short
    };
    let marks: Vec<Point> = marks.iter().filter(white).map(|mark| mark.at[0]).collect();
    let apart = marks.windows(2).map(|two| {
        let [a, b] = two else { return 0.0 };
        (b.x - a.x).hypot(b.y - a.y)
    });
    let even = apart.filter(|apart| (apart - 8.0).abs() < 0.2).count();
    assert!(even > 20, "{even} of {}", marks.len());
}

/// Page 152: what is known of an airway, and a button for each of its ends.
#[test]
fn the_window_of_an_airway_lies_as_in_the_figure() {
    let mut crew = Crew::aboard();
    show(&mut crew, "46-feature-airway-low");
    let area = window(&crew);
    assert_near(
        "window",
        [0.0, 0.0, area.w, area.h],
        [0.0, 0.0, 448.0, 448.0],
    );
    for (name, y) in [("V12", 46.0), ("MEA", 112.0), ("Distance", 138.0)] {
        let words = crew.words(name);
        let at = words.last().unwrap().at[0];
        assert_near(
            name,
            [at.x - area.x, at.y - area.y, 0.0, 0.0],
            [6.0, y, 0.0, 0.0],
        );
    }
    for (ident, y) in [("TSV", 195.0), ("GAMMA", 315.0)] {
        let looks = |act: &Act| match act {
            Act::All(acts) => acts
                .iter()
                .any(|act| matches!(act, Act::Take(PointFor::Look, point) if point.ident == ident)),
            _ => false,
        };
        assert_near(ident, button(&crew, looks), [4.0, y, 200.0, 79.0]);
    }
}

/// Pages 195 and 201: the legends of the radar and of the winds.
#[test]
fn the_legends_of_the_weather_lie_as_in_the_figures() {
    let mut crew = Crew::aboard();
    show(&mut crew, "24-legend-radar");
    let area = window_above(&crew, 300.0);
    assert_near(
        "window",
        [0.0, 0.0, area.w, area.h],
        [0.0, 0.0, 447.0, 323.0],
    );
    let next = |act: &Act| *act == Act::Tab(Tabs::Sky(WeatherChoice::Legend), 1);
    assert_near(
        "arrow",
        placed(&crew, area, next),
        [357.5, 34.0, 80.5, 78.0],
    );
    let bars = |crew: &Crew| -> Vec<Rect> {
        let marks = crew.painted();
        let of_bar = |mark: &&Mark| {
            let place = reach(mark);
            mark.shape == Shape::Filled && area.contains(mark.at[0]) && place.h == 56.0
        };
        marks.iter().filter(of_bar).map(reach).collect()
    };
    let bars = bars(&crew);
    let [first, last] = [bars.first(), bars.last()].map(|bar| from(area, *bar.unwrap()));
    assert_near("rain", first, [224.0, 126.5, 29.9, 56.0]);
    assert_near("no coverage", last, [224.0, 256.5, 206.5, 56.0]);

    let mut crew = Crew::aboard();
    show(&mut crew, "24-legend-wind");
    let discs = crew.painted().into_iter().filter_map(|mark| {
        let on_window = area.contains(mark.at[0]);
        (on_window && mark.shape == Shape::Disc(6.5)).then_some(mark.at[0])
    });
    let discs: Vec<_> = discs.map(|at| [at.x - area.x, at.y - area.y]).collect();
    assert_eq!(discs.len(), 12);
    for (index, [x, y]) in discs.into_iter().enumerate() {
        let column = [276.0, 379.0][index % 2];
        let row = 138.5 + 32.0 * (index / 2) as f32;
        assert_near("barb", [x, y, 0.0, 0.0], [column, row, 0.0, 0.0]);
    }
}
