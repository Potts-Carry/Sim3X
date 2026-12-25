//! The windows of the two bearing pointers, in the lower corners of the compass.

use sim_glass::{Align, FlightCaps, GroupId, Point, Rect, Theme, Ui, pt};

use sim3x_avionics::suite::nav::{Bearing, BearingSource};

use super::super::act::Act;
use super::super::style::{PLATE, distance, flight};
use super::Scene;

/// The first window names the pointer's source, or how far the airport is that it points at,
/// the second always how far its point is.
pub(super) fn draw(ui: &mut Ui<'_, '_, Act>, scene: &Scene<'_>) {
    let nav = &scene.suite.nav;
    let centre = scene.at.compass;
    let bottom = scene.at.area.bottom() - 25.0;
    let [first, second] = nav.bearing_sources;
    let [to_first, to_second] = &nav.bearings;
    if first != BearingSource::Off {
        let plate = Rect::new(centre.x - 262.0, bottom, 180.0, 24.0);
        let (y, middle) = (plate.centre().y, plate.centre().x + 6.0);
        ui.canvas.rounded(plate, 5.0, Some(PLATE), None);
        // What answers but gives no bearing is a localizer, which is no source of one.
        if to_first.bearing_deg.is_some() || to_first.ident.is_empty() {
            let left = pt(plate.x + 6.0, y);
            if let Some(name) = source_name(first) {
                let style = flight(FlightCaps::LABEL, Theme::WHITE).left();
                ui.canvas.text(left, style, &name);
            } else {
                how_far(ui, left, Align::Left, to_first);
            }
        }
        ident(ui, pt(middle, y), to_first);
        icon(ui, pt(plate.right() - 20.0, y), false);
    }
    if second != BearingSource::Off {
        let plate = Rect::new(centre.x + 82.0, bottom, 180.0, 24.0);
        let (y, middle) = (plate.centre().y, plate.centre().x - 6.0);
        ui.canvas.rounded(plate, 5.0, Some(PLATE), None);
        icon(ui, pt(plate.x + 20.0, y), true);
        ident(ui, pt(middle, y), to_second);
        let right = pt(plate.right() - 6.0, y);
        how_far(ui, right, Align::Right, to_second);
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

/// The pointer's own shape, to tell the two apart: a single arrow, or a hollow one.
fn icon(ui: &mut Ui<'_, '_, Act>, at: Point, double: bool) {
    let c = &mut *ui.canvas;
    let x = |dx: f32| at.x + dx;
    if double {
        let outline = [
            pt(x(-12.0), at.y - 2.5),
            pt(x(3.0), at.y - 2.5),
            pt(x(3.0), at.y - 7.0),
            pt(x(12.0), at.y),
            pt(x(3.0), at.y + 7.0),
            pt(x(3.0), at.y + 2.5),
            pt(x(-12.0), at.y + 2.5),
        ];
        c.outline(&outline, 1.6, Theme::CYAN);
        return;
    }
    c.line(pt(x(12.0), at.y), pt(x(-12.0), at.y), 1.6, Theme::CYAN);
    let head = [
        pt(x(-5.0), at.y - 6.0),
        pt(x(-12.0), at.y),
        pt(x(-5.0), at.y + 6.0),
    ];
    c.path(&head, 1.6, Theme::CYAN);
}
