//! What stands over the map: what is known of the waypoint.

use sim_glass::{PageCaps, Rect, Theme, Ui, pt};

use sim3x_avionics::earth::wrap_360;
use sim3x_avionics::navdata::{Airport, NavPoint, PointKind, Site, StationFacts, TimeZone, Usage};
use sim3x_avionics::regions;

use super::super::super::View;
use super::super::super::act::Act;
use super::super::super::fields;
use super::super::super::forms;
use super::super::super::style::{bold, compass, signed};
use super::morse;

/// What is written where the database has nothing.
const NOTHING: &str = "____";
/// Between the region and the code of a station, pixels.
const BESIDE_CODE: f32 = 16.0;

/// What a waypoint is, with who may land there when that is known.
pub(super) fn kind(point: &NavPoint, airport: Option<&Airport>) -> String {
    let what = match point.kind {
        PointKind::Airport => return landing_place(airport),
        PointKind::Vor => "VOR",
        PointKind::Ndb => "NDB",
        PointKind::Fix => "Intersection",
        PointKind::VisualPoint => "Visual Point",
        PointKind::User => "User Waypoint",
        PointKind::Runway => "Runway",
        PointKind::City => "City",
        PointKind::Centre => "ARTCC",
        PointKind::FlightService => "Flight Service",
    };
    what.to_owned()
}

fn landing_place(airport: Option<&Airport>) -> String {
    let (usage, site) = airport.map_or_else(Default::default, |a| (a.usage, a.site));
    let site = match site {
        Site::Land => "Airport",
        Site::Heliport => "Heliport",
        Site::Water => "Seaplane Base",
    };
    match usage {
        Usage::Public => format!("Public {site}"),
        Usage::Private => format!("Private {site}"),
        Usage::Military => format!("Military {site}"),
        Usage::Unknown => site.to_owned(),
    }
}

/// The city and the state or country, as far as they are known.
pub(super) fn whereabouts(view: &View<'_>, point: &NavPoint, airport: Option<&Airport>) -> String {
    let station = station(view, point);
    let of_station = || station.as_ref().map(|station| station.city.as_str());
    let city = airport.map(|airport| airport.city.as_str());
    let city = city.or_else(of_station).unwrap_or_default();
    let words = [city, point.region.as_str()];
    let known: Vec<&str> = words.into_iter().filter(|word| !word.is_empty()).collect();
    known.join(" ")
}

/// What the database has on a navaid or a radio site.
fn station(view: &View<'_>, point: &NavPoint) -> Option<StationFacts> {
    use PointKind::{Centre, FlightService, Ndb, Vor};
    let stands = matches!(point.kind, Vor | Ndb | Centre | FlightService);
    stands.then(|| view.db.station(point)).flatten()
}

/// The fuel sold at an airport.
fn fuel(airport: Option<&Airport>) -> String {
    let kinds = airport.map_or(&[][..], |airport| &airport.fuels);
    if !kinds.is_empty() {
        let names: Vec<&str> = kinds.iter().map(|kind| kind.name()).collect();
        return names.join(", ");
    }
    match airport.and_then(|airport| airport.fuel) {
        Some(true) => "Fuel Available".to_owned(),
        Some(false) => "No Fuel".to_owned(),
        None => format!("Fuel {NOTHING}"),
    }
}

/// How far the clocks of an airport are ahead of coordinated universal time, and how far they
/// are while they are put forward.
fn clocks(view: &View<'_>, airport: Option<&Airport>) -> String {
    let Some(zone) = airport.and_then(|airport| airport.time_zone) else {
        return format!("UTC {NOTHING}");
    };
    let standard = TimeZone {
        daylight: false,
        ..zone
    };
    let now = view.suite.sensed.utc_s.unwrap_or_default();
    let written = standard.written(now);
    if !zone.daylight {
        return written.to_string();
    }
    let forward = TimeZone {
        standard_min: zone.standard_min + 60,
        daylight: false,
    };
    let summer = forward.written(now);
    format!("{written} ({} DST)", summer.trim_start_matches("UTC"))
}

/// The two lines, each with a left and a right end. The right end of the first is for the region.
fn lines(view: &View<'_>, point: &NavPoint, airport: Option<&Airport>) -> [[String; 2]; 2] {
    let height = point.elevation_ft.map_or_else(
        || format!("{NOTHING}ft MSL"),
        |ft| signed(format!("{ft:.0}ft MSL")),
    );
    let tuned = || {
        point.khz.map_or_else(
            || NOTHING.to_owned(),
            |khz| {
                let (value, unit) = fields::frequency(khz);
                format!("{value} {unit}")
            },
        )
    };
    let nothing = String::new;
    let station = station(view, point);
    let class = || {
        let class = station.as_ref().and_then(|station| station.class);
        class.map_or(NOTHING, |class| class.word())
    };
    match point.kind {
        PointKind::Airport => [[height, nothing()], [fuel(airport), clocks(view, airport)]],
        PointKind::Vor => [
            [tuned(), nothing()],
            [
                format!("Class {}", class()),
                format!("Radial {}", radial(view, point)),
            ],
        ],
        PointKind::Ndb => [
            [tuned(), nothing()],
            [format!("Type {}", class()), nothing()],
        ],
        PointKind::Centre | PointKind::FlightService => {
            let voice = station.as_ref().and_then(|station| station.voice.as_ref());
            let voice = voice.map_or_else(nothing, |voice| {
                format!("VOR {} {}", voice.ident, fields::frequency(voice.khz).0)
            });
            [[tuned(), nothing()], [voice, nothing()]]
        }
        PointKind::User => [[height, nothing()], [nothing(), nothing()]],
        _ => [[nothing(), nothing()], [nothing(), nothing()]],
    }
}

/// The radial of the station the aircraft is on, by the magnetic north of the station.
fn radial(view: &View<'_>, station: &NavPoint) -> String {
    let Some(fix) = view.suite.sensed.gps else {
        return format!("{NOTHING}°");
    };
    let from = station.at.course_deg(fix.at) - view.db.variation_deg(station.at);
    format!("{}°M", compass(wrap_360(from)))
}

/// Writes them at the top of `inside`, over the map.
pub(super) fn draw(
    ui: &mut Ui<'_, '_, Act>,
    view: &View<'_>,
    inside: Rect,
    (point, airport): (&NavPoint, Option<&Airport>),
) {
    let line = |middle: f32| inside.part([0.5, middle - 8.0], [inside.w - 1.0, 16.0]);
    let [upper, lower] = [23.7, 48.7].map(line);
    for (cell, [left, right]) in [upper, lower].into_iter().zip(lines(view, point, airport)) {
        forms::facing(ui, cell, &left, &right);
    }
    let mut right = pt(upper.right(), upper.centre().y);
    if matches!(point.kind, PointKind::Vor | PointKind::Ndb) {
        right.x -= morse::draw(ui.canvas, right, &point.ident) + BESIDE_CODE;
    }
    if let Some(region) = regions::region(&point.region, point.at) {
        let style = bold(PageCaps::LABEL, Theme::WHITE).right();
        ui.canvas.text(right, style, region);
    }
}
