//! Where the waypoint page has what stands on it.

use sim_glass::{Rect, Theme, pt};

use super::super::album::show;
use super::super::crew::Crew;
use super::super::drawn::projection;
use super::super::painted::{Mark, Shape};
use super::{assert_near, from, placed};
use crate::unit::act::waypoint_tab::{CHARTS, INFO, RUNWAYS};
use crate::unit::act::{Act, Entry, PointFor, Tabs};
use crate::unit::popup;
use crate::unit::state::ChartAct;

/// Where the figure has the first tab and how far it is to the next.
const TABS: [f32; 6] = [465.0, 100.0, 92.0, 67.5, 77.0, 7.0];

/// Whether `mark` ends at `end` of the page at `area`, in the colour of an open frame.
fn runs_to(mark: &Mark, area: Rect, end: [f32; 2]) -> bool {
    let [x, y] = end;
    mark.colour == Theme::FRAME
        && mark.at.iter().any(|at| {
            let near = |found: f32, figure: f32| (found - figure).abs() <= 1.5;
            near(at.x - area.x, x) && near(at.y - area.y, y)
        })
}

/// Page 153: the box with the name, the panel with the map, and the tabs beside it. The one
/// in front opens into the panel.
#[test]
fn the_waypoint_page_lies_as_in_the_figure() {
    let mut crew = Crew::aboard();
    show(&mut crew, "22-waypoint-tab-0");
    let area = popup::area(&crew.flier.suite);
    let look = |act: &Act| *act == Act::Enter(Entry::Point(PointFor::Look));
    assert_near("name", placed(&crew, area, look), [11.0, 11.0, 546.0, 66.0]);
    let [x, first, wide, tall, pitch, count] = TABS;
    for index in INFO..=CHARTS {
        let tab = |act: &Act| *act == Act::Tab(Tabs::Waypoint, index);
        let y = first + pitch * index as f32;
        assert_near("tab", placed(&crew, area, tab), [x, y, wide, tall]);
    }
    assert_eq!(CHARTS - INFO + 1, count as usize);
    let map = projection(&crew).rect;
    assert_near("map", from(area, map), [20.0, 160.0, 435.5, 431.0]);
    for (words, x, y) in [
        ("KTST", 56.0, 32.0),
        ("Brg", 25.0, 617.0),
        ("Dist", 125.5, 617.0),
    ] {
        let places: Vec<_> = crew.words(words).iter().map(|mark| mark.at[0]).collect();
        let places = places.iter().map(|at| [at.x - area.x, at.y - area.y]);
        let places: Vec<_> = places.collect();
        let near = |at: &[f32; 2]| (at[0] - x).abs() <= 1.0 && (at[1] - y).abs() <= 1.0;
        assert!(places.iter().any(near), "{words}: {places:?}");
    }

    // The frame of the panel goes out round the tab in front and round no other.
    for (tab, front) in [(INFO, 0.0), (RUNWAYS, 2.0)] {
        crew.tap(&Act::Tab(Tabs::Waypoint, tab));
        let outer = crew.painted().into_iter().filter(|mark| {
            let y = first + pitch * front;
            mark.shape == Shape::Stroke
                && runs_to(mark, area, [x, y - 5.0])
                && runs_to(mark, area, [x + wide, y + 5.0])
                && runs_to(mark, area, [x, y + tall + 5.0])
        });
        assert_eq!(outer.count(), 1, "{tab}");
    }
}

/// Page 154, whose panel of 510 pixels has the map less high: the two buttons beneath it and
/// what is told of the runway.
#[test]
fn the_runway_tab_lies_as_in_the_figure() {
    let mut crew = Crew::aboard();
    show(&mut crew, "22-waypoint-runway-lights");
    crew.pass(0.5);
    let area = popup::area(&crew.flier.suite);
    let panel = area.part([10.0, 87.0], [455.0, 554.0]);
    let map = crew.frame().maps().last().unwrap().rect;
    assert_near("map", from(panel, map), [9.4, 9.4, 436.0, 309.0]);
    let beneath = Rect::new(
        panel.x,
        map.bottom(),
        panel.w,
        panel.bottom() - map.bottom(),
    );
    let mut buttons = crew.unit.hits.iter().filter(|hit| {
        (hit.rect.y - beneath.y - 8.0).abs() <= 1.0 && beneath.contains(hit.rect.centre())
    });
    for (name, x, wide) in [("runway", 9.4, 206.0), ("lights", 228.0, 150.0)] {
        let rect = buttons.next().unwrap().rect;
        assert_near(name, from(beneath, rect), [x, 8.0, wide, 65.5]);
    }
    assert!(buttons.next().is_none());
    for (words, x, y) in [("Hard Surface", 13.3, 97.5), ("Wind", 228.0, 97.5)] {
        let at = crew.words(words)[0].at[0];
        let found = [at.x - beneath.x, at.y - beneath.y, 0.0, 0.0];
        assert_near(words, found, [x, y, 0.0, 0.0]);
    }
    let lights = crew.words("122.800");
    assert!(lights.iter().any(|mark| mark.colour == Theme::WHITE));
}

/// Page 270: the name of the chart over the chart, with the key that expands it in the
/// corner. Where there is none a banner says so.
#[test]
fn the_charts_tab_lies_as_in_the_figure() {
    let mut crew = Crew::aboard();
    show(&mut crew, "22-waypoint-chart-approach");
    let area = popup::area(&crew.flier.suite);
    let panel = area.part([10.0, 87.0], [455.0, 554.0]);
    let expand = |act: &Act| *act == Act::Chart(ChartAct::Expand);
    let key = placed(&crew, panel, expand);
    assert_near("key", key, [7.0, 476.0, 73.0, 71.0]);
    let chart = |act: &Act| matches!(act, Act::Chart(ChartAct::Look(_)));
    let chart = placed(&crew, panel, chart);
    assert_near("chart", chart, [7.0, 79.5, 441.0, 467.5]);

    let mut crew = Crew::aboard();
    show(&mut crew, "22-waypoint-chart-not-available");
    let at = crew.words("Chart Not Available")[0].at[0];
    let banner = Rect::centred(pt(at.x, at.y), 259.0, 79.0);
    let ground = crew.painted().into_iter().find(|mark| {
        let on = |at: &sim_glass::Point| banner.inset(-1.0).contains(*at);
        mark.colour == Theme::BLACK && mark.shape == Shape::Filled && mark.at.iter().all(on)
    });
    assert!(ground.is_some());
}
