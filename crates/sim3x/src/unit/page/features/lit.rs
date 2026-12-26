//! The white disc on which stands what the pointer is on.

use sim_glass::{Canvas, MapProjection, Point, Rect, Rgba8, Theme};

use sim3x_avionics::navdata::PointKind;
use sim3x_avionics::sensed::AdvisoryKind;

use super::super::super::View;
use super::super::super::act::Page;
use super::super::super::detail::Shows;
use super::super::super::symbols::{self, Ground};
use super::super::layers;
use super::super::weather::Report;
use super::found::Feature;

/// The dark edge round a disc, pixels.
const EDGE_PX: f32 = 2.0;
/// Radius of the disc of the pointer where there is nothing to stand on it, and the side of
/// the dot in its middle: pages 211 and 212.
const BARE_PX: f32 = 11.4;
const DOT_PX: f32 = 5.0;
/// How far the box stays from the pointer where the disc does not ask for more: page 142 has
/// it over an airport beside which the report is lit, page 229 over traffic.
const CLEAR_PX: f32 = 18.0;
/// Radius of the disc behind a pilot's report, page 209, and of the ring round its sign, which
/// is as large as the disc of that sign.
const PILOT_PX: f32 = 24.0;
const SIGN_PX: f32 = 16.7;
/// Radius and width of the ring round what cannot be drawn again on a disc.
const RING: [f32; 2] = [16.5, 2.6];

/// Radius of the sign of a point and of the disc behind it. Page 148 shows it of an airport;
/// the disc of a smaller sign is that of a report on page 205.
const fn of_point(kind: PointKind) -> [f32; 2] {
    match kind {
        PointKind::Airport => [12.9, 21.9],
        _ => [9.0, 15.0],
    }
}

/// The disc behind the report of an airport, on the map and on the page of the weather.
const fn of_airport_report(page: Page) -> f32 {
    match page {
        Page::Weather => 14.5,
        _ => 11.2,
    }
}

/// Draws a disc and gives how far the box over it stays from its middle.
fn disc(c: &mut Canvas<'_>, at: Point, radius: f32) -> f32 {
    c.disc(at, radius + EDGE_PX, Theme::BLACK);
    c.disc(at, radius, Theme::WHITE);
    radius + EDGE_PX
}

/// The pointer at a place where nothing stands.
fn bare(c: &mut Canvas<'_>, at: Point) -> f32 {
    let clear = disc(c, at, BARE_PX);
    c.fill(Rect::centred(at, DOT_PX, DOT_PX), Theme::BLACK);
    clear
}

/// Lights the feature the pointer is on, or draws the pointer itself. Gives how far over the
/// pointer the box with what is known stands.
pub(super) fn draw(
    c: &mut Canvas<'_>,
    view: &View<'_>,
    map: &MapProjection,
    (feature, pointer): (Option<&Feature<'_>>, Point),
) -> f32 {
    match feature {
        None | Some(Feature::Airspace(_) | Feature::Surface(_)) => bare(c, pointer),
        Some(Feature::Airway(leg)) => {
            let ends = leg.ends.each_ref();
            let [from, to] = ends.map(|end| map.project(end.at.lat_deg, end.at.lon_deg));
            c.edged_line(from, to, 3.0, Shows::on(view, map).ground().ink());
            CLEAR_PX
        }
        Some(Feature::Sky(part)) => match (part.area, part.report()) {
            // The ring of a flight restriction stays as it is, with the pointer on it.
            (Some(area), _) if matches!(area.kind, AdvisoryKind::FlightRestriction { .. }) => {
                bare(c, pointer)
            }
            (Some(area), _) => {
                layers::chosen_advisory(c, map, area);
                CLEAR_PX
            }
            (None, Some(Report::Airport(report))) => {
                let radius = of_airport_report(view.state.page);
                disc(c, layers::report_place(map, report.at), radius);
                layers::metars(c, map, std::slice::from_ref(report));
                CLEAR_PX
            }
            (None, Some(Report::Pilot(report))) => {
                let clear = disc(c, pointer, PILOT_PX);
                c.ring(pointer, SIGN_PX, 1.0, Rgba8::rgb(150, 154, 158));
                layers::pilot_sign(c, (pointer, SIGN_PX), report.of);
                clear
            }
            (None, None) if part.at.is_some() => ring(c, pointer),
            (None, None) => bare(c, pointer),
        },
        Some(Feature::Point(point)) => {
            let [sign, radius] = of_point(point.kind);
            let clear = disc(c, pointer, radius);
            let place = ((pointer, sign), map.screen_angle(0.0));
            symbols::known_turned(c, view.db, place, point, Ground::Coloured);
            clear
        }
        // It stands on a disc where the traffic is drawn.
        Some(Feature::Traffic(_)) => CLEAR_PX,
        Some(Feature::Obstacle(_)) => ring(c, pointer),
    }
}

fn ring(c: &mut Canvas<'_>, at: Point) -> f32 {
    let [radius, wide] = RING;
    c.ring(at, radius, wide + 2.4, Theme::BLACK);
    c.ring(at, radius, wide, Theme::WHITE);
    radius + wide
}
