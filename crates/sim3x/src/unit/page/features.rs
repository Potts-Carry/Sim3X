//! The pointer on the map, and what is known of the thing it points at.

mod found;
mod strip;
mod surface;

use sim_glass::{ButtonLook, Canvas, MapProjection, PageCaps, Point, Rect, Rgba8, Theme, Ui, pt};

use sim3x_avionics::earth::LatLon;
use sim3x_avionics::navdata::NavPoint;
use sim3x_avionics::suite::hazards::TrafficTrack;

use super::super::View;
use super::super::act::{Act, MapAct};
use super::super::detail::Shows;
use super::super::forms;
use super::super::pad::place::unnamed;
use super::super::style::bold;
use super::super::symbols::{self, Ground};
use super::picking;

use found::Feature;
pub(crate) use found::inside;

/// Size of the button that sets the place a distance is measured from.
const REFERENCE: [f32; 2] = [87.0, 94.0];

/// How much of the foot of a map `wide` pixels wide is taken while something is looked at
/// or looked for.
pub(super) fn strip_h(view: &View<'_>, wide: f32) -> f32 {
    if view.state.picking.is_some() {
        picking::STRIP_H
    } else if view.state.map.points() {
        strip::height(wide)
    } else {
        0.0
    }
}

/// The same at the left, where a button stands on the strip while a distance is measured.
pub(super) fn left_h(view: &View<'_>, wide: f32) -> f32 {
    let [_, button] = REFERENCE;
    let on_strip = if view.state.map.measuring {
        button + 8.0
    } else {
        0.0
    };
    strip_h(view, wide) + on_strip
}

/// The pointer and what it points at.
pub(super) fn draw(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, map: &MapProjection) {
    let look = &view.state.map;
    // The pointer stands on the aircraft until the pilot moves it.
    let here = view.suite.sensed.gps.map(|fix| fix.at);
    let Some(at) = look.cursor.or(here.filter(|_| look.measuring)) else {
        return;
    };
    let features = found::found(view, map, at);
    let feature = features.get(chosen(view, features.len()));
    // The pointer stands on what it found.
    let on = feature.and_then(Feature::at).unwrap_or(at);
    let place = |at: LatLon| map.project(at.lat_deg, at.lon_deg);
    let pointer = place(on);
    let ground = Shows::on(view, map).ground();
    if let Some(feature) = feature {
        light(ui.canvas, view, map, feature, ground);
    }
    if let Some(from) = look.measured_from {
        measured(ui.canvas, [place(from), pointer], ground);
    }
    arrow(ui, pointer);
    let (_, foot) = map.rect.split_bottom(strip::height(map.rect.w));
    let start = look.measured_from.or(here);
    strip::draw(ui, view, foot, (feature, features.len() > 1), (start, on));
    if look.measuring {
        let [w, h] = REFERENCE;
        let button = Rect::new(foot.x + 4.0, foot.y - h - 4.0, w, h);
        reference(ui, button, on);
    }
    // Zooming can leave the pointer beside the map.
    let shown = feature.filter(|_| map.rect.contains(pointer));
    if let Some(feature) = shown {
        balloon(ui, map.rect, pointer, &feature.lines());
    }
}

/// The waypoints at a place on the map, the nearest first.
pub(crate) fn waypoints_at(view: &View<'_>, map: &MapProjection, at: LatLon) -> Vec<NavPoint> {
    let there = found::found(view, map, at).into_iter();
    let points = there.filter_map(|feature| match feature {
        Feature::Point(point) => Some(point.clone()),
        _ => None,
    });
    points.collect()
}

/// The waypoint the pointer is on: of several things there the one being looked at first,
/// and of a bare place a waypoint made there.
pub(crate) fn pointed(view: &View<'_>, map: &MapProjection) -> Option<NavPoint> {
    let at = view.state.map.cursor?;
    let mut there = found::found(view, map, at);
    let first = chosen(view, there.len()).min(there.len());
    there.rotate_left(first);
    let point = there.into_iter().find_map(|feature| match feature {
        Feature::Point(point) => Some(point.clone()),
        _ => None,
    });
    Some(point.unwrap_or_else(|| unnamed(at, view.db)))
}

/// The aircraft that is looked at.
pub(super) fn traffic_at<'a>(view: &View<'a>, map: &MapProjection) -> Option<&'a TrafficTrack> {
    let there = found::found(view, map, view.state.map.cursor?);
    match there.get(chosen(view, there.len())) {
        Some(Feature::Traffic(track)) => Some(track),
        _ => None,
    }
}

/// Which of `count` things at the pointer is looked at.
fn chosen(view: &View<'_>, count: usize) -> usize {
    let count = i32::try_from(count).unwrap_or(1).max(1);
    usize::try_from(view.state.map.feature.rem_euclid(count)).unwrap_or(0)
}

/// Sets a feature off from what lies round it.
fn light(
    c: &mut Canvas<'_>,
    view: &View<'_>,
    map: &MapProjection,
    feature: &Feature<'_>,
    ground: Ground,
) {
    let place = |at: LatLon| map.project(at.lat_deg, at.lon_deg);
    match feature {
        Feature::Airway(leg) => {
            let [from, to] = leg.ends.each_ref().map(|end| place(end.at));
            c.edged_line(from, to, 3.0, ground.ink());
        }
        Feature::Sky(part) if part.area.is_some() => {
            if let Some(area) = part.area {
                super::layers::chosen_advisory(c, map, area);
            }
        }
        Feature::Point(point) => {
            let at = place(point.at);
            c.disc(at, 18.0, Theme::BLACK);
            c.disc(at, 16.5, Theme::WHITE);
            symbols::known(c, view.db, (at, 11.0), point, Ground::Coloured);
        }
        // It stands on a white ground where the traffic is drawn.
        Feature::Traffic(_) => {}
        _ => {
            if let Some(at) = feature.at() {
                c.ring(place(at), 16.5, 5.0, Theme::BLACK);
                c.ring(place(at), 16.5, 2.6, Theme::WHITE);
            }
        }
    }
}

/// The dotted line between the two points a distance is measured between.
fn measured(c: &mut Canvas<'_>, ends: [Point; 2], ground: Ground) {
    c.path(&ends, 3.4, ground.edge());
    super::chart_frame::dotted(c, &ends, 2.4, ground.ink());
}

/// The button that measures from the place of the pointer.
fn reference(ui: &mut Ui<'_, '_, Act>, button: Rect, on: LatLon) {
    const PIN: Rgba8 = Rgba8::rgb(96, 186, 236);
    ui.button_body(button, ButtonLook::default());
    let at = pt(button.centre().x, button.y + 38.0);
    ui.canvas.placed(at, 1.1, |c| {
        c.line(pt(0.0, 2.0), pt(0.0, 13.0), 1.8, Theme::LABEL);
        c.line(pt(-7.0, 2.0), pt(7.0, 2.0), 3.0, PIN);
        c.fill(Rect::centred(pt(0.0, -4.0), 7.0, 10.0), PIN);
        c.line(pt(-6.0, -10.0), pt(6.0, -10.0), 3.0, PIN);
    });
    let words = pt(button.centre().x, button.bottom() - 18.0);
    ui.canvas
        .text(words, bold(PageCaps::ROW, Theme::WHITE), "Set Ref");
    ui.hit(button, Act::Map(MapAct::Reference(on)));
}

/// The white box with what is known of the feature, clear of the pointer.
fn balloon(ui: &mut Ui<'_, '_, Act>, rect: Rect, pointer: Point, lines: &[String]) {
    const LINE: f32 = 19.0;
    let style = bold(PageCaps::LABEL, Theme::BLACK);
    let widest = (rect.w * 0.55).min(320.0);
    let mut text = Vec::new();
    for line in lines {
        text.extend(forms::wrapped(ui, style, widest, line));
    }
    text.truncate(8);
    let widths = text.iter().map(|line| ui.canvas.width(style, line));
    let wide = widths.fold(60.0, f32::max).min(widest) + 18.0;
    let tall = text.len() as f32 * LINE + 8.0;
    let x = (pointer.x - wide / 2.0).clamp(rect.x + 52.0, rect.right() - wide - 52.0);
    let above = pointer.y - tall - 26.0;
    let y = if above > rect.y + 4.0 {
        above
    } else {
        pointer.y + 30.0
    };
    let plate = Rect::new(x, y, wide, tall);
    ui.canvas.fill(plate, Theme::WHITE);
    ui.canvas.frame(plate, 1.5, Theme::BLACK);
    for (index, line) in text.iter().enumerate() {
        let at = pt(
            plate.centre().x,
            plate.y + 4.0 + (index as f32 + 0.5) * LINE,
        );
        ui.canvas.text_fitted(at, style, widest, line);
    }
}

fn arrow(ui: &mut Ui<'_, '_, Act>, tip: Point) {
    let shape = [
        tip,
        pt(tip.x + 5.0, tip.y + 17.0),
        pt(tip.x + 9.0, tip.y + 10.0),
        pt(tip.x + 17.0, tip.y + 9.0),
    ];
    ui.canvas
        .edged_polygon(&shape, Theme::WHITE, 1.5, Theme::BLACK);
}
