//! Where the weather page has its products and what is chosen of one.

use sim_glass::{Rect, Rgba8, Theme, pt};

use super::super::album::show_page;
use super::super::crew::Crew;
use super::super::drawn::projection;
use super::super::painted::Shape;
use super::{assert_near, placed};
use crate::unit::act::{Act, Page, Tabs, WeatherChoice};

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
