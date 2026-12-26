//! The line each class of airspace is drawn with.

use sim_glass::{Rgba8, Theme};

use super::super::album::set_map;
use super::super::crew::Crew;
use super::super::drawn::{circle, covered, off, on_screen, projection};
use super::super::ink::{Ink, Line};
use sim3x_avionics::navdata::{Airspace, AirspaceClass as Class};
use sim3x_avionics::suite::settings::{MapType, Shown};

/// What a line looks like, whatever its colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Look {
    Whole,
    Dashes,
    /// Thin, with thick marks on it.
    Swelling,
    /// Across it, side by side.
    Blocks,
    Teeth,
    /// Separate marks with a part along it and a part across it.
    Tees,
}

/// The family of a colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Hue {
    Blue,
    Purple,
    Brown,
}

fn hue(colour: Rgba8) -> Hue {
    let [r, g, b] = [colour.r, colour.g, colour.b].map(i32::from);
    if r > b {
        Hue::Brown
    } else if r - g > 12 {
        Hue::Purple
    } else {
        Hue::Blue
    }
}

/// The map with one airspace round the aircraft, as an outline of `NM` with many sides.
fn with(class: Class, map_type: MapType) -> Crew {
    let mut crew = Crew::aboard();
    crew.flier.world.airspaces = vec![Airspace {
        name: "TEST".to_owned(),
        class,
        floor_ft: 0.0,
        ceiling_ft: 3_000.0,
        agency: None,
        outline: circle(NM, SIDES),
    }];
    set_map(&mut crew, |map| {
        map.map_type = map_type;
        map.airspaces.labels = Shown::Off;
        map.airports.runway_extensions = Shown::Off;
        map.layers.traffic = false;
        map.layers.weather = false;
    });
    crew.unit.state.map.zoom(1);
    crew.pass(0.5);
    crew
}

const NM: f64 = 5.0;
const SIDES: u16 = 24;

/// The lines drawn along the outline, those of each colour and width together, and the
/// outline itself.
fn drawn(crew: &Crew) -> (Vec<Vec<Line>>, Line) {
    let map = projection(crew);
    let mut points: Vec<_> = circle(NM, SIDES)
        .into_iter()
        .map(|at| on_screen(&map, at))
        .collect();
    points.push(points[0]);
    let middle = on_screen(&map, crew.flier.suite.sensed.gps.unwrap().at);
    let radius = (points[0].x - middle.x).hypot(points[0].y - middle.y);
    let mut kinds: Vec<Vec<Line>> = Vec::new();
    for line in Ink::of(crew.frame()).lines {
        let off = |p: &sim_glass::Point| (p.x - middle.x).hypot(p.y - middle.y) - radius;
        if !line.points.iter().all(|p| (-7.0..3.5).contains(&off(p))) {
            continue;
        }
        let same =
            |kind: &&mut Vec<Line>| kind[0].colour == line.colour && kind[0].width == line.width;
        match kinds.iter_mut().find(same) {
            Some(kind) => kind.push(line),
            None => kinds.push(vec![line]),
        }
    }
    // The mark of a runway or of a station may touch the outline once.
    kinds.retain(|kind| kind.iter().map(|line| line.points.len()).sum::<usize>() > 20);
    let around = Line {
        points,
        width: 1.0,
        colour: Theme::WHITE,
    };
    (kinds, around)
}

fn length(line: &Line) -> f32 {
    let sides = line.points.iter().zip(line.points.iter().skip(1));
    sides.map(|(a, b)| (a.x - b.x).hypot(a.y - b.y)).sum()
}

fn look_of(kinds: &[Vec<Line>], around: &Line) -> (Look, Hue, f32) {
    let top = kinds.last().unwrap();
    let (first, width) = (&top[0], top[0].width);
    let share = covered(around, &top.iter().collect::<Vec<_>>());
    let points: usize = top.iter().map(|line| line.points.len()).sum();
    // Blocks are lines that run across the outline.
    let across = |line: &Line| {
        let ends = [line.points[0], line.points[line.points.len() - 1]];
        let [a, b] = ends.map(|p| off(around, p));
        a.max(b) > 1.5
    };
    let look = if points > 4 * usize::from(SIDES) && share > 0.95 && length(first) > 200.0 {
        Look::Teeth
    } else if share > 0.95 {
        Look::Whole
    } else if top.iter().all(across) {
        Look::Blocks
    } else if top.iter().any(across) {
        Look::Tees
    } else {
        let beneath = kinds.iter().rev().nth(1);
        let thin = beneath.filter(|kind| kind[0].colour == first.colour);
        thin.map_or(Look::Dashes, |kind| {
            assert!(kind[0].width < width);
            Look::Swelling
        })
    };
    (look, hue(first.colour), width)
}

#[test]
fn each_class_has_its_own_line_on_a_coloured_map() {
    let table = [
        (Class::A, Look::Whole, Hue::Purple),
        (Class::B, Look::Whole, Hue::Blue),
        (Class::C, Look::Whole, Hue::Purple),
        (Class::D, Look::Dashes, Hue::Blue),
        (Class::E, Look::Whole, Hue::Blue),
        (Class::RadarService, Look::Whole, Hue::Purple),
        (Class::ModeCVeil, Look::Whole, Hue::Purple),
        (Class::Restricted, Look::Teeth, Hue::Blue),
        (Class::Prohibited, Look::Teeth, Hue::Blue),
        (Class::Warning, Look::Teeth, Hue::Blue),
        (Class::Military, Look::Teeth, Hue::Purple),
        (Class::Alert, Look::Blocks, Hue::Blue),
        (Class::Radar, Look::Dashes, Hue::Purple),
        (Class::TrafficZone, Look::Dashes, Hue::Purple),
        (Class::MilitaryZone, Look::Dashes, Hue::Blue),
        (Class::Identification, Look::Swelling, Hue::Purple),
        (Class::Other, Look::Blocks, Hue::Purple),
        (Class::EuroAirway, Look::Blocks, Hue::Purple),
    ];
    let mut widths = Vec::new();
    for (class, look, colour) in table {
        let (kinds, around) = drawn(&with(class, MapType::Vfr));
        let (seen, hue, width) = look_of(&kinds, &around);
        assert_eq!((seen, hue), (look, colour), "{class:?}");
        // A darker line beneath sets it off from the ground.
        assert!(kinds.len() >= 2, "{class:?}");
        widths.push((class, width));
    }
    let width = |of| widths.iter().find(|(class, _)| *class == of).unwrap().1;
    // A veil is thin and the area of a radar service pale, so that neither is taken for
    // Class C.
    assert!(width(Class::ModeCVeil) < width(Class::C) * 0.6);
}

/// As on the screens of 190-02472-00 Rev. F, section 5.4.
#[test]
fn class_b_and_class_d_have_the_blues_of_the_screen() {
    for (class, colour) in [
        (Class::B, Rgba8::rgb(120, 120, 240)),
        (Class::D, Rgba8::rgb(120, 176, 248)),
    ] {
        let (kinds, _) = drawn(&with(class, MapType::Vfr));
        assert_eq!(kinds.last().unwrap()[0].colour, colour, "{class:?}");
    }
}

/// The table of airspaces of 190-02472-00 Rev. F, section 11.
#[test]
fn the_blocks_of_an_alert_area_stand_apart_each_with_its_own_dark_edge() {
    for class in [Class::Alert, Class::Other] {
        let (kinds, _) = drawn(&with(class, MapType::Vfr));
        let [edges, blocks] = &kinds[..] else {
            panic!("{class:?}: {} kinds", kinds.len());
        };
        assert_eq!(edges.len(), blocks.len(), "{class:?}");
        let light = |line: &Line| u16::from(line.colour.g) + u16::from(line.colour.b);
        for (edge, block) in edges.iter().zip(blocks) {
            assert_eq!(edge.points, block.points);
            assert!(edge.width > block.width + 1.0 && light(edge) < light(block));
        }
        // Ground shows between the edges of one and the next.
        let apart = edges.windows(2).map(|pair| {
            let [a, b] = [pair[0].points[0], pair[1].points[0]];
            (a.x - b.x).hypot(a.y - b.y) - pair[0].width
        });
        let open = apart.filter(|gap| *gap > 1.0).count();
        assert!(open * 10 > edges.len() * 8, "{class:?}: {open}");
    }
}

#[test]
fn a_map_for_instruments_has_thin_lines_of_its_own_colours() {
    let table = [
        (Class::A, Look::Whole, Hue::Blue),
        (Class::B, Look::Whole, Hue::Blue),
        (Class::C, Look::Whole, Hue::Blue),
        (Class::D, Look::Dashes, Hue::Blue),
        (Class::E, Look::Whole, Hue::Blue),
        (Class::RadarService, Look::Whole, Hue::Blue),
        (Class::ModeCVeil, Look::Blocks, Hue::Purple),
        (Class::Restricted, Look::Tees, Hue::Blue),
        (Class::Prohibited, Look::Tees, Hue::Blue),
        (Class::Warning, Look::Tees, Hue::Blue),
        (Class::Military, Look::Tees, Hue::Brown),
        (Class::Alert, Look::Blocks, Hue::Brown),
        (Class::Radar, Look::Dashes, Hue::Brown),
        (Class::TrafficZone, Look::Dashes, Hue::Brown),
        (Class::MilitaryZone, Look::Dashes, Hue::Brown),
        (Class::Identification, Look::Blocks, Hue::Purple),
        (Class::Other, Look::Blocks, Hue::Purple),
        (Class::EuroAirway, Look::Blocks, Hue::Purple),
    ];
    for (class, look, colour) in table {
        let (kinds, around) = drawn(&with(class, MapType::Ifr));
        let (seen, hue, _) = look_of(&kinds, &around);
        assert_eq!((seen, hue), (look, colour), "{class:?}");
        assert_eq!(kinds.len(), 1, "{class:?}: nothing beneath it on white");
    }
}

/// The table of airspaces of 190-02472-00 Rev. F, section 11: a tick is a quarter as wide as
/// from one to the next, and no line joins the marks.
#[test]
fn the_marks_of_a_map_for_instruments_are_fine_and_stand_apart() {
    for class in [Class::Alert, Class::Other] {
        let (kinds, _) = drawn(&with(class, MapType::Ifr));
        let ticks = &kinds[0];
        let steps = ticks.windows(2).map(|pair| {
            let [a, b] = [pair[0].points[0], pair[1].points[0]];
            (a.x - b.x).hypot(a.y - b.y)
        });
        let fine = steps.filter(|step| (step / ticks[0].width - 4.0).abs() < 0.2);
        assert!(fine.count() * 10 > ticks.len() * 7, "{class:?}");
    }
    for class in [Class::Military, Class::Restricted] {
        let (kinds, around) = drawn(&with(class, MapType::Ifr));
        assert!(kinds[0].iter().all(|line| length(line) < 7.0), "{class:?}");
        let share = covered(&around, &kinds[0].iter().collect::<Vec<_>>());
        assert!((0.4..0.85).contains(&share), "{class:?}: {share}");
    }
}
