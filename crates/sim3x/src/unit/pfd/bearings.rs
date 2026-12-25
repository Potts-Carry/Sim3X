//! The windows of the two bearing pointers, in the lower corners of the compass.

use sim_glass::{Align, FlightCaps, GroupId, Point, Theme, Ui, pt};

use sim3x_avionics::suite::nav::{Bearing, BearingSource};

use super::super::act::Act;
use super::super::style::{PLATE, distance, flight};
use super::Scene;
use super::hsi::RADIUS;

/// How far below the centre of the compass the windows begin, and how far beside it they end.
const TOP: f32 = 121.0;
const END: f32 = 246.5;

/// The first window names the pointer's source, or how far the airport is that it points at,
/// the second always how far its point is.
pub(super) fn draw(ui: &mut Ui<'_, '_, Act>, scene: &Scene<'_>) {
    let nav = &scene.suite.nav;
    let centre = scene.at.compass;
    let y = centre.y + TOP + 12.0;
    let [first, second] = nav.bearing_sources;
    let [to_first, to_second] = &nav.bearings;
    if first != BearingSource::Off {
        window(ui, scene, -1.0);
        // What answers but gives no bearing is a localizer, which is no source of one.
        if to_first.bearing_deg.is_some() || to_first.ident.is_empty() {
            let left = pt(centre.x - 242.5, y);
            if let Some(name) = source_name(first) {
                let style = flight(FlightCaps::LABEL, Theme::WHITE).left();
                ui.canvas.text(left, style, &name);
            } else {
                how_far(ui, left, Align::Left, to_first);
            }
        }
        ident(ui, pt(centre.x - 168.0, y), to_first);
        icon(ui, pt(centre.x - 107.0, y), false);
    }
    if second != BearingSource::Off {
        window(ui, scene, 1.0);
        icon(ui, pt(centre.x + 107.0, y), true);
        ident(ui, pt(centre.x + 159.0, y), to_second);
        how_far(ui, pt(centre.x + 241.5, y), Align::Right, to_second);
    }
}

/// Letters the distance to where the pointer points, its unit smaller.
fn how_far(ui: &mut Ui<'_, '_, Act>, at: Point, align: Align, to: &Bearing) {
    let far = to.distance_nm;
    let unit = if far.is_some() { "NM" } else { "" };
    let far = far.map_or_else(|| "_._".to_owned(), distance);
    let style = flight(FlightCaps::LABEL, Theme::WHITE).of(GroupId::BearingPointers);
    let runs = [(style, far.as_str()), (style.sized(FlightCaps::FINE), unit)];
    ui.canvas.runs(at, align, &runs);
}

/// The ground of a window on the `side` of the compass, which it goes round.
fn window(ui: &mut Ui<'_, '_, Act>, scene: &Scene<'_>, side: f32) {
    let foot = scene.at.area.bottom() - 1.0 - scene.at.compass.y;
    let steps = 6_u8;
    let round = (0..=steps).map(|step| {
        let y = TOP + (foot - TOP) * f32::from(step) / f32::from(steps);
        let around = RADIUS + 24.0;
        ((around * around - y * y).max(0.0).sqrt(), y)
    });
    let outer = [
        (END, foot),
        (END, TOP + 5.0),
        (END - 1.5, TOP + 1.5),
        (END - 5.0, TOP),
    ];
    let shape: Vec<_> = outer
        .into_iter()
        .chain(round)
        .map(|(x, y)| pt(scene.at.compass.x + side * x, scene.at.compass.y + y))
        .collect();
    ui.canvas.polygon(&shape, PLATE);
}

/// The name of the source; an airport has its distance there.
fn source_name(source: BearingSource) -> Option<String> {
    match source {
        BearingSource::Vloc(n) => Some(format!("NAV{}", n + 1)),
        BearingSource::Gps => Some("GPS".to_owned()),
        BearingSource::Off | BearingSource::NearestAirport | BearingSource::BestAirport => None,
    }
}

/// What the pointer points at.
fn ident(ui: &mut Ui<'_, '_, Act>, at: Point, to: &Bearing) {
    let words = if to.ident.is_empty() {
        "NO DATA"
    } else {
        to.ident.as_str()
    };
    ui.canvas
        .text(at, flight(FlightCaps::LABEL, Theme::CYAN), words);
}

/// The pointer's own shape, to tell the two apart, toward what it names.
fn icon(ui: &mut Ui<'_, '_, Act>, at: Point, double: bool) {
    let side = if double { 1.0 } else { -1.0 };
    let place = |(x, y): (f32, f32)| pt(at.x + side * x, at.y + y);
    let head = [(1.0, -6.0), (8.0, 0.0), (1.0, 6.0)];
    let body = [(4.5, -3.5), (-8.0, -3.5), (-8.0, 3.5), (4.5, 3.5)];
    let lines: &[&[(f32, f32)]] = if double {
        &[
            &head,
            &body,
            &[(8.0, 0.0), (12.0, 0.0)],
            &[(-12.0, 0.0), (-8.0, 0.0)],
        ]
    } else {
        &[&head, &[(-12.0, 0.0), (12.0, 0.0)]]
    };
    for line in lines {
        let line: Vec<_> = line.iter().copied().map(place).collect();
        ui.canvas.path(&line, 1.8, Theme::CYAN);
    }
}
