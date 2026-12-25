//! Where the weather page has its products and what is chosen of one.

use sim_glass::{Point, Rect, Rgba8, Theme, pt};

use sim3x_avionics::demo::FIELD;
use sim3x_avionics::sensed::{Intensity, Reported};

use super::super::album::show_page;
use super::super::crew::Crew;
use super::super::drawn::{on_screen, projection};
use super::super::ink::Ink;
use super::super::painted::Shape;
use super::{assert_near, from, placed, window};
use crate::unit::act::{Act, HazardWindow, MapAct, Page, Popup, Tabs, WeatherChoice};

/// The colours of the arrows above and beneath the tabs of the column.
fn arrows(crew: &Crew, column: Rect) -> [Rgba8; 2] {
    let painted = crew.painted();
    [column.y + 10.0, column.bottom() - 9.0].map(|y| {
        let arrow = painted.iter().find(|mark| {
            let level = mark.at.iter().all(|at| (at.y - y).abs() < 5.0);
            mark.shape == Shape::Filled
                && mark.at.len() == 3
                && level
                && column.contains(mark.at[0])
        });
        arrow.unwrap().colour
    })
}

/// Pages 197 to 207: five products beneath each other, the one that is shown open to the map.
#[test]
fn the_products_are_tabs_beside_the_map() {
    let mut crew = Crew::aboard();
    show_page(&mut crew, Page::Weather);
    let map = projection(&crew).rect;
    assert_near("map", placed_map(map), [0.0, 0.0, 472.5, 652.0]);
    let column = Rect::new(map.right(), map.y, 87.5, map.h);
    for (index, y) in [25.4, 147.9, 270.5, 393.1, 515.7].into_iter().enumerate() {
        let tab = placed(&crew, column, |act| *act == Act::Tab(Tabs::Weather, index));
        assert_near("tab", tab, [1.0, y, 86.5, 112.5]);
    }
    assert_eq!(arrows(&crew, column), [Theme::DISABLED, Theme::GREEN]);
    // What the arrow leads to comes in sight beneath the others.
    crew.tap(&Act::Tab(Tabs::Weather, 5));
    let last = placed(&crew, column, |act| *act == Act::Tab(Tabs::Weather, 5));
    assert_near("last", last, [1.0, 515.7, 86.5, 112.5]);
    assert_eq!(arrows(&crew, column), [Theme::GREEN; 2]);
    // It is open to the map: no line between them, though there is one beside the others.
    let line = |y: f32| {
        let at = pt(column.x + 1.0, column.y + y);
        let over = crew.painted().into_iter().rev();
        let mut over = over.filter(|mark| mark.shape == Shape::Filled && mark.covers(at));
        over.next().unwrap().colour
    };
    assert_eq!([line(570.0), line(505.0)], [Theme::WINDOW, Theme::FRAME]);
}

fn placed_map(map: Rect) -> [f32; 4] {
    [map.x - 720.0, map.y - 60.0, map.w, map.h]
}

/// Page 199: the box in the corner of the map, with the arrows to the other altitudes.
#[test]
fn what_is_chosen_of_a_product_stands_in_the_corner_of_the_map() {
    let mut crew = Crew::aboard();
    show_page(&mut crew, Page::Weather);
    crew.tap(&Act::Tab(Tabs::Weather, 2));
    let map = projection(&crew).rect;
    let next = placed(&crew, map, |act| {
        *act == Act::Tab(Tabs::Sky(WeatherChoice::Winds), 1)
    });
    assert_near("arrow", next, [305.5, 5.3, 60.0, 59.0]);
}

/// Page 283: a page of its own with a line across the whole of it. The title stands in the
/// middle in ours; how far from the sides the lines begin follows from that.
#[test]
fn the_data_link_has_a_page_of_its_own() {
    let mut crew = Crew::aboard();
    crew.open(Popup::Hazard(HazardWindow::DataLink));
    let page = Rect::new(720.0, 60.0, 560.0, 686.0);
    assert_near("page", from(page, window(&crew)), [0.0, 0.0, 560.0, 686.0]);
    let ink = Ink::of(crew.frame());
    for (name, left, down) in [
        ("Device", 25.0, 64.5),
        ("GPS Position", 25.0, 114.5),
        ("Air-To-Air Traffic", 25.0, 214.5),
        ("AIRMETs", 36.5, 257.5),
    ] {
        let word = ink.words_in(page).find(|word| word.text == name).unwrap();
        let at = [word.at.x - page.x, word.at.y - page.y];
        assert_near(name, [at[0], at[1], 0.0, 0.0], [left, down, 0.0, 0.0]);
    }
    let last = ink
        .words_in(page)
        .find(|word| word.text == "Winds Aloft")
        .unwrap();
    assert!(
        last.at.y + last.size / 2.0 < page.bottom() - 4.0,
        "{last:?}"
    );
    let rules = crew.painted_in(page.inset(-1.0), crate::unit::forms::GROUP);
    let across: Vec<[f32; 3]> = rules
        .iter()
        .filter(|mark| mark.shape == Shape::Stroke)
        .map(|mark| {
            [
                mark.at[0].x - page.x,
                mark.at[1].x - page.x,
                mark.at[0].y - page.y,
            ]
        })
        .collect();
    let [[left, right, down]] = across[..] else {
        panic!("{across:?}");
    };
    assert_near("rule", [left, right, down, 0.0], [0.0, 560.0, 241.5, 0.0]);
    // Four boxes of the signal, 24 pixels apart.
    let signal = Rect::new(page.x + 400.0, page.y + 152.0, 160.0, 25.0);
    let boxes: Vec<f32> = crew
        .painted_in(signal, Theme::WHITE)
        .into_iter()
        .filter(|mark| mark.shape == Shape::Outline)
        .map(|mark| mark.at[0].x - page.x)
        .collect();
    assert_eq!(boxes, [445.0, 469.0, 493.0, 517.0]);
}

/// Pages 142, 148 and 205: a triangle beside the airport, a little lower, without the line of
/// the flags in the lists.
#[test]
fn the_report_of_an_airport_is_a_triangle_beside_it() {
    let mut crew = Crew::aboard();
    show_page(&mut crew, Page::Weather);
    crew.unit.state.map.act(MapAct::Go(FIELD));
    crew.tap(&Act::Tab(Tabs::Weather, 5));
    crew.pass(0.5);
    let map = projection(&crew);
    let reports = &crew.flier.suite.sensed.weather.as_ref().unwrap().metars;
    let ink = Ink::of(crew.frame());
    let inside = map.rect.inset(30.0);
    let shown = reports.iter().map(|metar| on_screen(&map, metar.at));
    let shown: Vec<Point> = shown.filter(|at| inside.contains(*at)).collect();
    assert!(!shown.is_empty());
    for at in shown {
        let there = ink.fills.iter().filter(|fill| fill.corners == 3);
        let there = there.map(|fill| fill.over).find(|over| {
            let [x, y] = [over.centre().x - at.x, over.centre().y - at.y];
            (x + 21.7).abs() < 0.5 && (y - 5.5).abs() < 0.5
        });
        let over = there.unwrap();
        assert!((over.w - 13.2).abs() < 0.1 && (over.h - 14.4).abs() < 0.1);
    }
}

/// Pages 209 and 210: a sign is 0.62 as wide as its disc. The feet of moderate turbulence
/// point inward, and the tooth of light ice reaches out of its bowl.
#[test]
fn the_signs_of_what_pilots_report_have_the_shapes_of_the_table() {
    let mut crew = Crew::aboard();
    show_page(&mut crew, Page::Weather);
    crew.unit.state.tabs.insert(Tabs::Weather, 10);
    crew.pass(0.5);
    let mut strokes = |of: Reported| {
        let weather = crew.flier.suite.sensed.weather.as_ref().unwrap();
        let report = weather.pilot_reports.iter().find(|report| report.of == of);
        let place = report.unwrap().at;
        crew.unit.state.map.act(MapAct::Go(place));
        crew.look();
        let at = on_screen(&projection(&crew), place);
        let ink = Ink::of(crew.frame());
        let share = |point: &Point| [point.x - at.x, point.y - at.y].map(|by| by / 15.0);
        let all = ink.lines.iter().map(|line| line.points.iter().map(share));
        let all = all.map(Iterator::collect::<Vec<[f32; 2]>>);
        let inside = |points: &Vec<[f32; 2]>| points.iter().all(|[x, y]| x.hypot(*y) < 0.8);
        all.filter(inside).collect::<Vec<_>>()
    };
    let near = |found: &[[f32; 2]], figure: &[[f32; 2]]| {
        let pairs = found.iter().flatten().zip(figure.iter().flatten());
        found.len() == figure.len() && pairs.clone().all(|(a, b)| (a - b).abs() < 0.02)
    };
    let peak = [
        [-0.2, 0.44],
        [-0.495, 0.44],
        [0.0, -0.55],
        [0.495, 0.44],
        [0.2, 0.44],
    ];
    let bumps = strokes(Reported::Turbulence(Intensity::Moderate));
    assert!(bumps.iter().any(|found| near(found, &peak)), "{bumps:?}");
    let tooth = [[0.0, -0.29], [0.0, 0.6]];
    let ice = strokes(Reported::Icing(Intensity::Light));
    assert!(ice.iter().any(|found| near(found, &tooth)), "{ice:?}");
    let bowl = ice.iter().find(|found| found.len() > 2).unwrap();
    let deepest = bowl.iter().map(|[_, y]| *y).fold(f32::MIN, f32::max);
    assert!((bowl[0][0] + 0.5).abs() < 0.02 && (deepest - 0.32).abs() < 0.02);
}
