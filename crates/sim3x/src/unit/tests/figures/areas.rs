//! How the outlines of areas on a map are drawn, at rest and with the pointer on them.

use sim_glass::{Point, Theme, pt};

use sim3x_avionics::demo::FIELD;
use sim3x_avionics::sensed::{AdvisoryKind, AirmetKind};

use super::super::album::show_page;
use super::super::crew::Crew;
use super::super::drawn::{on_screen, projection};
use super::super::ink::{Ink, Line};
use crate::unit::act::{Act, MapAct, Page, Tabs, WeatherChoice};
use crate::unit::page::layers::advisory_colour;

const AIRMETS: usize = 6;
const CENTRE_ADVISORIES: usize = 7;
const RESTRICTIONS: usize = 9;

/// A product of the weather page, with the pointer so far from the field on a course.
fn pointing(product: usize, [course_deg, nm]: [f64; 2]) -> Ink {
    let mut crew = Crew::aboard();
    show_page(&mut crew, Page::Weather);
    crew.unit.state.tabs.insert(Tabs::Weather, product);
    crew.pass(0.5);
    crew.unit.state.map.range = 16;
    let at = FIELD.moved(course_deg, nm);
    crew.unit.state.map.act(MapAct::Go(at));
    crew.pass(0.5);
    Ink::of(crew.frame())
}

fn length(line: &Line) -> f32 {
    let sides = line.points.iter().zip(line.points.iter().skip(1));
    sides.map(|(a, b)| (b.x - a.x).hypot(b.y - a.y)).sum()
}

/// The lines as wide as `width` with more than a dash of length.
fn bands(ink: &Ink, width: f32) -> Vec<&Line> {
    let wide = |line: &&Line| (line.width - width).abs() < 0.01 && length(line) > 30.0;
    ink.lines.iter().filter(wide).collect()
}

/// Pages 206 and 207: dashes of 6.4 pixels, 11.7 apart, and round what is looked at a band
/// of 15 pixels with a whole line on it.
#[test]
fn a_graphical_airmet_has_fine_dashes_and_a_wide_band_while_it_is_looked_at() {
    let ink = pointing(AIRMETS, [285.0, 50.0]);
    let [band] = bands(&ink, 15.0).try_into().unwrap();
    assert_eq!(band.colour, Theme::WHITE);
    let [on_it] = bands(&ink, 5.5).try_into().unwrap();
    let turbulence = advisory_colour(AdvisoryKind::Airmet(AirmetKind::Turbulence));
    assert_eq!((on_it.colour, &on_it.points), (turbulence, &band.points));
    let icing = advisory_colour(AdvisoryKind::Airmet(AirmetKind::Icing));
    let dashes: Vec<&Line> = ink
        .lines_of(icing)
        .filter(|line| line.width == 3.0)
        .collect();
    assert!(dashes.len() > 10);
    // The ends of a line are round and stand out by half its width.
    let whole = dashes.iter().map(|dash| length(dash) + dash.width);
    assert!((whole.fold(0.0, f32::max) - 6.4).abs() < 0.05);
    let starts = dashes.iter().zip(dashes.iter().skip(1));
    let steps = starts.map(|(one, next)| {
        let [from, to] = [one, next].map(|dash| dash.points[0]);
        (to.x - from.x).hypot(to.y - from.y)
    });
    let straight = steps.filter(|step| (step - 11.7).abs() < 0.05).count();
    assert!(
        straight * 2 > dashes.len(),
        "{straight} of {}",
        dashes.len()
    );
}

/// Page 206, where the area is told in words: the band is narrower and has dashes on it.
#[test]
fn an_advisory_in_words_has_dashes_on_its_band() {
    let ink = pointing(CENTRE_ADVISORIES, [262.0, 30.0]);
    let [band] = bands(&ink, 10.3).try_into().unwrap();
    assert_eq!(band.colour, Theme::WHITE);
    let colour = advisory_colour(AdvisoryKind::CentreAdvisory);
    let on_it = ink.lines_of(colour).filter(|line| line.width == 3.8);
    assert!(on_it.count() > 5);
}

/// Page 208: a red line of four pixels, nothing over the ground within, and the pointer on it
/// without any band.
#[test]
fn a_flight_restriction_is_a_red_line_and_stays_one_under_the_pointer() {
    let ink = pointing(RESTRICTIONS, [225.0, 16.0]);
    let red = ink.lines_of(Theme::RED).filter(|line| line.width == 4.0);
    assert!(red.count() > 0);
    assert!(bands(&ink, 10.3).is_empty() && bands(&ink, 15.0).is_empty());
    let tints = ink.fills.iter().filter(|fill| {
        let sheer = fill.colour.a < 255;
        [Theme::RED, Theme::YELLOW]
            .iter()
            .any(|of| sheer && Theme::with_alpha(fill.colour, 255) == *of)
    });
    assert_eq!(tints.count(), 0);
    let pointer = ink.fills.iter().filter(|fill| {
        fill.colour == Theme::WHITE && fill.corners == 0 && (fill.over.w - 22.8).abs() < 0.1
    });
    assert_eq!(pointer.count(), 1);
}

/// "16000ft" on a dashed line in the figure of 190-02472-00 Rev. F, section 7.1, on graphical
/// AIRMETs.
#[test]
fn the_freezing_level_is_an_open_line_with_its_height_on_it() {
    let mut crew = Crew::aboard();
    show_page(&mut crew, Page::Weather);
    crew.unit.state.tabs.insert(Tabs::Weather, AIRMETS);
    crew.pass(0.5);
    // Twenty miles on the scale: the line is all on the map and long enough for many dashes.
    crew.unit.state.map.range = 14;
    let chosen = AirmetKind::ALL
        .iter()
        .position(|kind| *kind == AirmetKind::FreezingLevel);
    let kind = AdvisoryKind::Airmet(AirmetKind::FreezingLevel);
    // The box of the kinds leads from one to the next alone.
    for index in 0..=chosen.unwrap() {
        crew.tap(&Act::Tab(Tabs::Sky(WeatherChoice::Airmets), index + 1));
    }
    assert_eq!(crew.lettered("Freezing Level"), 1);
    let map = projection(&crew);
    let ink = Ink::of(crew.frame());
    let mut heights = ink.words.iter().filter(|word| word.text == "8000ft");
    let height = heights.next().unwrap();
    assert!(heights.next().is_none() && map.rect.contains(height.at));
    let dashes: Vec<&Line> = ink.lines_of(advisory_colour(kind)).collect();
    assert!(dashes.len() > 10, "{} dashes", dashes.len());
    let off = |at: Point| {
        let points = dashes.iter().flat_map(|dash| &dash.points);
        let far = points.map(|p| (p.x - at.x).hypot(p.y - at.y));
        far.fold(f32::INFINITY, f32::min)
    };
    assert!(off(height.at) < 12.0);
    // No line closes it from its last point to its first.
    let weather = crew.flier.suite.sensed.weather.as_ref().unwrap();
    let line = weather.advisories.iter().find(|a| a.kind == kind).unwrap();
    let [first, last] = [line.outline.first(), line.outline.last()];
    let [a, b] = [first, last].map(|at| on_screen(&map, *at.unwrap()));
    let middle = pt((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
    let whole = (a.x - b.x).hypot(a.y - b.y);
    assert!(off(middle) > whole / 10.0, "{} of {whole}", off(middle));
}
