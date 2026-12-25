//! The points of a map with their names, and the flight plan.

use sim_glass::{
    Canvas, GlassError, MapProjection, PageCaps, Point, Rect, Rgba8, Theme, polar, pt,
};

use sim3x_avionics::Suite;
use sim3x_avionics::earth::{LatLon, METRES_PER_NM};
use sim3x_avionics::navdata::{Airport, AirportMark, NavDb, NavPoint, NavaidKind, PointKind};
use sim3x_avionics::suite::fms::PlanPoint;

use super::super::super::View;
use super::super::super::detail::Shows;
use super::super::super::painter::Painter;
use super::super::super::style::{bold, plain};
use super::super::super::symbols::{self, Ground};
use super::names::{self, Name};
use super::{Room, may_show};

/// Half the size of an airport with services, pixels; other symbols go by it.
pub(super) const AIRPORT_PX: f32 = 11.5;
/// Half the size of a navaid.
const NAVAID_PX: f32 = 8.5;
/// Half the size of a fix.
const FIX_PX: f32 = 7.0;
/// Half the size of a point of the plan.
const PLANNED_PX: f32 = 10.5;
/// The edge round letters on coloured ground, pixels.
const EDGE_PX: f32 = 1.6;
/// Points drawn into one scene: each may have four lines of nine runs, one for its letters
/// and eight for their edge.
const IN_A_SCENE: usize = 40;

/// Width of the leg being flown and of the others, pixels.
pub(crate) const LEG_PX: [f32; 2] = [5.6, 3.0];

/// The name of a point of the plan on its plate over the symbol at `at`: the one flown to
/// magenta on black, the others black on white.
fn plan_name(c: &mut Canvas<'_>, at: Point, text: &str, active: bool) {
    const TALL: f32 = 20.0;
    let (letters, plate, edge) = if active {
        (Theme::MAGENTA, Theme::BLACK, Theme::WHITE)
    } else {
        (Theme::BLACK, Theme::WHITE, Theme::BLACK)
    };
    let style = bold(PageCaps::SMALL, letters);
    let middle = pt(at.x, at.y - PLANNED_PX - 3.0 - TALL / 2.0);
    let plate_at = Rect::centred(middle, c.width(style, text) + 8.0, TALL);
    c.fill(plate_at, plate);
    c.frame(plate_at, 1.5, edge);
    c.text(middle, style, text);
}

/// Letters of the height `cap` that read on the ground of a map: with a dark edge where it
/// is coloured, thin and black where it is white.
fn lettered(c: &mut Canvas<'_>, (at, cap): (Point, f32), text: &str, ground: Ground) {
    match ground {
        Ground::Coloured => {
            c.rimmed_text(at, bold(cap, Theme::WHITE), (EDGE_PX, Theme::BLACK), text);
        }
        Ground::White => c.text(at, plain(cap, Theme::BLACK), text),
    }
}

/// The symbol of a point.
#[derive(Debug, Clone, Copy)]
enum Mark<'a> {
    /// Of an airport.
    Airport(&'a AirportMark),
    /// None, where the runways of an airport are drawn in place of it.
    Runways,
    /// Of a navaid.
    Navaid(NavaidKind),
    /// Of any other place.
    Place(&'a NavPoint),
}

/// A point where it is drawn.
#[derive(Debug, Clone, Copy)]
struct Placed<'a> {
    at: Point,
    /// Half the size of its symbol, pixels.
    half: f32,
    mark: Mark<'a>,
    ident: &'a str,
    /// The height of its identifier.
    cap: f32,
    name: Option<&'a Name>,
}

impl Placed<'_> {
    fn draw(&self, c: &mut Canvas<'_>, ground: Ground) {
        let Self { at, half, .. } = *self;
        match self.mark {
            Mark::Airport(mark) => symbols::airport(c, at, half, mark, ground),
            Mark::Runways => {}
            Mark::Navaid(kind) => symbols::navaid(c, at, half, kind, ground),
            Mark::Place(point) => symbols::place(c, at, half, point, ground),
        }
        let gap = match self.mark {
            Mark::Airport(_) | Mark::Runways => names::AIRPORT_GAP,
            _ => 2.5 + self.cap / 2.0,
        };
        let foot = at.y - half - gap;
        let Some(name) = self.name else {
            return lettered(c, (pt(at.x, foot), self.cap), self.ident, ground);
        };
        let ident = pt(at.x, foot - name.high());
        lettered(c, (ident, self.cap), self.ident, ground);
        for (high, line) in name.heights().zip(&name.lines) {
            lettered(c, (pt(at.x, foot - high), name.cap), line, ground);
        }
    }

    /// The room its symbol and its identifier keep from others, as wide as the identifier.
    fn keeps(&self) -> Rect {
        Rect::centred(self.at, names::wide(self.ident, self.cap), 20.0)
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

/// The airports, navaids, fixes and stored waypoints where they stand on `map`, the airports
/// with the names `room` has. None stands on another, or on a point of the plan, which
/// letters its own.
fn placed<'a>(view: &View<'a>, map: &MapProjection, room: &'a Room) -> Vec<Placed<'a>> {
    let shows = Shows::on(view, map);
    let around = &view.cache.around;
    let airports = around.marks.iter().map(|mark| {
        let ident = &mark.point.ident;
        let drawn = shows.pavement() && has_runways(&around.airports, ident);
        let symbol = if drawn {
            Mark::Runways
        } else {
            Mark::Airport(mark)
        };
        let looks = (symbol, AIRPORT_PX, names::airport_cap(mark));
        (&mark.point, looks, room.name(ident))
    });
    let navaids = around.navaids.iter().map(|mark| {
        let looks = (Mark::Navaid(mark.kind), NAVAID_PX, names::NAVAID_CAP);
        (&mark.point, looks, None)
    });
    let users = view.suite.fms.user_points.iter();
    let users = users.filter(|_| shows.place(PointKind::User));
    let places = around.fixes.iter().chain(users).map(|point| {
        let half = if point.kind == PointKind::Fix {
            FIX_PX
        } else {
            NAVAID_PX
        };
        (point, (Mark::Place(point), half, names::PLACE_CAP), None)
    });
    let changed = view.state.draft.iter().flat_map(|draft| &draft.plan.points);
    let planned = drawn_with_the_plan(view.suite).map(|(_, planned)| planned);
    let planned = planned.chain(changed).map(|planned| planned.point.at);
    let mut taken: Vec<Rect> = planned
        .map(|at| map.project(at.lat_deg, at.lon_deg))
        .map(|at| Rect::centred(at, names::wide("", 0.0), 20.0))
        .collect();
    let mut stand = Vec::new();
    for (point, (mark, half, cap), name) in airports.chain(navaids).chain(places) {
        let placed = Placed {
            at: map.project(point.at.lat_deg, point.at.lon_deg),
            half,
            mark,
            ident: &point.ident,
            cap: names::chosen(&shows, point.kind, cap),
            name,
        };
        let keeps = placed.keeps();
        let crowds = |other: &Rect| super::room::overlap(other, &keeps);
        if map.rect.inset(4.0).contains(placed.at) && !taken.iter().any(crowds) {
            taken.push(keeps);
            stand.push(placed);
        }
    }
    stand
}

/// The compass roses round the navaids that bearings are taken from.
fn roses(c: &mut Canvas<'_>, view: &View<'_>, map: &MapProjection, ground: Ground) {
    let navaids = view.cache.around.navaids.iter();
    for mark in navaids.filter(|mark| has_rose(mark.kind)) {
        rose(c, map, (mark.point.at, view.db), ground);
    }
}

/// The points of a map, in as many scenes as they need.
pub(crate) fn points(
    p: &mut Painter<'_>,
    view: &View<'_>,
    map: &MapProjection,
    room: &Room,
) -> Result<(), GlassError> {
    let ground = Shows::on(view, map).ground();
    let clip = map.rect;
    p.scene(|ui| ui.clip(clip, |ui| roses(ui.canvas, view, map, ground)))?;
    for part in placed(view, map, room).chunks(IN_A_SCENE) {
        p.scene(|ui| {
            ui.clip(clip, |ui| {
                for point in part {
                    point.draw(ui.canvas, ground);
                }
            });
        })?;
    }
    Ok(())
}

/// The points of a small map: those there is room for in a part of a scene.
pub(crate) fn few_points(c: &mut Canvas<'_>, view: &View<'_>, map: &MapProjection) {
    let ground = Shows::on(view, map).ground();
    roses(c, view, map, ground);
    let room = Room::on(view, map);
    for point in placed(view, map, &room).iter().take(IN_A_SCENE) {
        point.draw(c, ground);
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
        self::planned(c, view.db, (at, &planned.point), lit, ground);
    }
}

/// The symbol of a point of a plan at `at`, with its name on a plate.
pub(crate) fn planned(
    c: &mut Canvas<'_>,
    db: &dyn NavDb,
    (at, point): (Point, &NavPoint),
    active: bool,
    ground: Ground,
) {
    symbols::known(c, db, (at, PLANNED_PX), point, ground);
    plan_name(c, at, &point.ident, active);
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
