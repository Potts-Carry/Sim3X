//! The points of a map with their names, and the flight plan.

use sim_glass::{Canvas, MapProjection, PageCaps, Point, Rect, Rgba8, Theme, polar, pt};

use sim3x_avionics::Suite;
use sim3x_avionics::earth::{LatLon, METRES_PER_NM};
use sim3x_avionics::navdata::{Airport, NavDb, NavPoint, NavaidKind, PointKind};
use sim3x_avionics::suite::fms::PlanPoint;

use super::super::super::View;
use super::super::super::detail::Shows;
use super::super::super::style::narrow;
use super::super::super::symbols::{self, Ground};
use super::names::Name;
use super::{Room, may_show};

/// Half the size of an airport with services, pixels; other symbols go by it.
pub(super) const AIRPORT_PX: f32 = 11.5;
/// Half the size of a navaid.
const NAVAID_PX: f32 = 8.5;
/// Half the size of a fix.
const FIX_PX: f32 = 7.0;

/// Width of the leg being flown and of the others, pixels.
pub(crate) const LEG_PX: [f32; 2] = [5.6, 3.0];

/// The name of a point of the plan on its plate: the one flown to magenta on black, the
/// others black on white.
fn plan_name(c: &mut Canvas<'_>, at: Point, text: &str, active: bool) {
    let (letters, plate, edge) = if active {
        (Theme::MAGENTA, Theme::BLACK, Theme::WHITE)
    } else {
        (Theme::BLACK, Theme::WHITE, Theme::BLACK)
    };
    let style = narrow(PageCaps::LABEL, letters);
    let plate_at = Rect::centred(at, c.width(style, text) + 8.0, 16.0);
    c.fill(plate_at, plate);
    c.frame(plate_at, 1.2, edge);
    c.text(at, style, text);
}

/// A name on a shaded plate, so it reads over the ground.
pub(crate) fn label(
    c: &mut Canvas<'_>,
    (at, size): (Point, f32),
    colour: Rgba8,
    text: &str,
    ground: Ground,
) {
    let style = narrow(size, colour);
    let wide = c.width(style, text) + 5.0;
    c.fill(Rect::centred(at, wide, size + 4.0), ground.plate());
    c.text(at, style, text);
}

/// The size of the identifier of a point of `kind`, pixels.
pub(super) fn ident_size(shows: &Shows, kind: PointKind) -> f32 {
    10.0 * shows.text(kind).factor()
}

/// The points of a map as they are drawn: each finds the room the others left.
struct Placed<'c, 'b> {
    c: &'c mut Canvas<'b>,
    map: MapProjection,
    shows: Shows,
    taken: Vec<Point>,
}

impl Placed<'_, '_> {
    /// Draws `point` with its identifier, and a `name` under that, by `symbol`, where there
    /// is room.
    fn put(
        &mut self,
        (point, name): (&NavPoint, Option<&Name>),
        half: f32,
        symbol: impl FnOnce(&mut Canvas<'_>, Point, f32, Ground),
    ) {
        let at = self.map.project(point.at.lat_deg, point.at.lon_deg);
        let crowds = |other: &Point| (other.x - at.x).abs() < 34.0 && (other.y - at.y).abs() < 20.0;
        if !self.map.rect.inset(4.0).contains(at) || self.taken.iter().any(crowds) {
            return;
        }
        self.taken.push(at);
        let ground = self.shows.ground();
        symbol(self.c, at, half, ground);
        let size = ident_size(&self.shows, point.kind);
        let high = name.map_or(0.0, Name::high);
        let above = pt(at.x, at.y - half - 3.0 - size / 2.0 - high);
        self.letter(above, size, &point.ident);
        let Some(name) = name else { return };
        let mut line_at = pt(at.x, at.y - half - 3.0 - high + name.line_high() / 2.0);
        for line in &name.lines {
            self.letter(line_at, name.size, line);
            line_at.y += name.line_high();
        }
    }

    fn letter(&mut self, at: Point, size: f32, text: &str) {
        match self.shows.ground() {
            Ground::Coloured => {
                label(self.c, (at, size), Theme::WHITE, text, Ground::Coloured);
            }
            Ground::White => {
                self.c.text(at, narrow(size + 1.0, Theme::BLACK), text);
            }
        }
    }
}

/// Radius of the compass rose round a station, nautical miles.
const ROSE_NM: f64 = 10.0;

/// Whether bearings are taken from a station of `kind`.
const fn has_rose(kind: NavaidKind) -> bool {
    !matches!(
        kind,
        NavaidKind::Ndb | NavaidKind::Locator | NavaidKind::Dme
    )
}

/// The compass rose round a station at `at`, with a tick at each ten degrees and a long one
/// at each thirty by its magnetic north.
fn rose(c: &mut Canvas<'_>, map: &MapProjection, (at, db): (LatLon, &dyn NavDb), ground: Ground) {
    const TEAL: Rgba8 = Rgba8::rgb(44, 146, 150);
    const GREY: Rgba8 = Rgba8::rgb(120, 126, 130);
    /// A smaller circle has no room for its station.
    const LEAST_PX: f32 = 22.0;
    let radius = (ROSE_NM * METRES_PER_NM / map.metres_per_pixel()) as f32;
    let centre = map.project(at.lat_deg, at.lon_deg);
    let corners = [-radius, radius].map(|by| pt(centre.x + by, centre.y + by));
    if radius < LEAST_PX || !may_show(&corners, map.rect) {
        return;
    }
    let ink = match ground {
        Ground::Coloured => TEAL,
        Ground::White => GREY,
    };
    c.ring(centre, radius, 1.0, ink);
    let north = db.variation_deg(at);
    for step in 0..36_u8 {
        let angle = map.screen_angle(f64::from(step) * 10.0 + north);
        let part = if step % 3 == 0 { 1.0 } else { 0.5 };
        let ends = [radius, radius - (radius * 0.13).min(14.0) * part];
        let [rim, end] = ends.map(|r| polar(centre, r, angle));
        if map.rect.contains(rim) {
            c.line(rim, end, 1.0, ink);
        }
    }
}

/// Whether the runways of the airport `ident` can be drawn in place of its symbol.
fn has_runways(airports: &[Airport], ident: &str) -> bool {
    let airport = airports.iter().find(|a| a.point.ident == ident);
    airport.is_some_and(|airport| !airport.runways.is_empty())
}

/// The airports, navaids, fixes and stored waypoints; the airports with the names `room` has.
pub(crate) fn points(c: &mut Canvas<'_>, view: &View<'_>, map: &MapProjection, room: &Room) {
    let shows = Shows::on(view, map);
    let ground = shows.ground();
    let around = &view.cache.around;
    // The plan letters its own points over these, and keeps the room around them.
    let changed = view.state.draft.iter().flat_map(|draft| &draft.plan.points);
    let planned = drawn_with_the_plan(view.suite).map(|(_, planned)| planned);
    let taken = planned
        .chain(changed)
        .map(|planned| planned.point.at)
        .map(|at| map.project(at.lat_deg, at.lon_deg))
        .collect();
    let mut placed = Placed {
        c,
        map: *map,
        shows,
        taken,
    };
    for mark in &around.marks {
        let drawn = shows.pavement() && has_runways(&around.airports, &mark.point.ident);
        let named = (&mark.point, room.name(&mark.point.ident));
        placed.put(named, AIRPORT_PX, |c, at, half, ground| {
            if !drawn {
                symbols::airport(c, at, half, mark, ground);
            }
        });
    }
    for mark in around.navaids.iter().filter(|mark| has_rose(mark.kind)) {
        rose(placed.c, map, (mark.point.at, view.db), ground);
    }
    for mark in &around.navaids {
        placed.put((&mark.point, None), NAVAID_PX, |c, at, half, ground| {
            symbols::navaid(c, at, half, mark.kind, ground);
        });
    }
    let users = view.suite.fms.user_points.iter();
    let users = users.filter(|_| shows.place(PointKind::User));
    for point in around.fixes.iter().chain(users) {
        let half = if point.kind == PointKind::Fix {
            FIX_PX
        } else {
            NAVAID_PX
        };
        placed.put((point, None), half, |c, at, half, ground| {
            symbols::place(c, at, half, point, ground);
        });
    }
}

/// The flight plan: the leg being flown in magenta with a light core, the others white.
pub(crate) fn plan(c: &mut Canvas<'_>, view: &View<'_>, map: &MapProjection) {
    let suite = view.suite;
    let place = |at: LatLon| map.project(at.lat_deg, at.lon_deg);
    let fms = &suite.fms;
    let points = &fms.plan.points;
    let active = fms.active_index();
    let [flown_px, other_px] = LEG_PX;
    let ground = Shows::on(view, map).ground();
    let leg = |c: &mut Canvas<'_>, [from, to]: [LatLon; 2], width: f32, colour: Rgba8| {
        let ends = [place(from), place(to)];
        if ground == Ground::White {
            c.path(&ends, width + 2.4, Theme::BLACK);
        }
        let [from, to] = ends;
        c.edged_line(from, to, width, colour);
    };
    for (index, (a, b)) in (1..).zip(points.iter().zip(points.iter().skip(1))) {
        if Some(index) != active {
            leg(c, [a.point.at, b.point.at], other_px, Theme::WHITE);
        }
    }
    if let Some(ends) = flown(suite) {
        leg(c, ends, flown_px, Theme::MAGENTA);
        let [from, to] = ends.map(place);
        c.line(from, to, 2.2, Theme::with_alpha(Theme::WHITE, 235));
    }
    for (index, planned) in drawn_with_the_plan(suite) {
        let at = place(planned.point.at);
        if !map.rect.inset(4.0).contains(at) {
            continue;
        }
        let lit = Some(index) == active || (active.is_none() && index == points.len());
        symbols::known(c, view.db, (at, 10.5), &planned.point, ground);
        let above = pt(at.x + 6.0, at.y - 21.0);
        plan_name(c, above, &planned.point.ident, lit);
    }
}

/// The points of the plan, and the one flown direct to that is not in it, with their places.
fn drawn_with_the_plan(suite: &Suite) -> impl Iterator<Item = (usize, &PlanPoint)> {
    let fms = &suite.fms;
    let direct = fms.leg.iter().map(|leg| &leg.to);
    let direct = direct.filter(|_| fms.active_index().is_none());
    fms.plan.points.iter().chain(direct).enumerate()
}

/// The two ends of the course being flown: the leg, or a course the pilot holds, which
/// runs through its point.
fn flown(suite: &Suite) -> Option<[LatLon; 2]> {
    const HELD_NM: f64 = 60.0;
    let fms = &suite.fms;
    let leg = fms.leg.as_ref()?;
    let to = leg.to.point.at;
    Some(match (fms.obs_deg(), fms.guidance) {
        (Some(_), Some(held)) => {
            [180.0, 0.0].map(|turned| to.moved(held.course_deg + turned, HELD_NM))
        }
        _ => [leg.from, to],
    })
}
