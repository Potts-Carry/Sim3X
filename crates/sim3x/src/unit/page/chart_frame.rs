//! Where a map looks, and what stands round it: the range, the north arrow, the zoom
//! buttons and the compass arc.

mod keys;
mod strokes;

use sim_glass::{
    MapContent, MapProjection, MapView, Point, Rect, Rgba8, Theme, TopDownView, Ui, polar, pt,
};

use sim3x_avionics::Suite;
use sim3x_avionics::earth::{FEET_PER_NM, LatLon, METRES_PER_NM, wrap_360};
use sim3x_avionics::suite::settings::{ColourMode, MapOrientation};

use super::super::View;
use super::super::act::{Act, MapAct, Page};
use super::super::detail::Shows;
use super::super::state::{MapLook, nearest_range, north_is_set};
use super::super::style::{bold, compass};
use super::super::symbols::Ground;

pub(crate) use keys::zoom_buttons;
pub(crate) use strokes::{Pattern, blocks, dashed, dotted, patterned, toothed};

/// How far down the map the aircraft stands when the way ahead is up, as a part of its
/// height.
const AHEAD: f32 = 0.68;
/// Length of the scale bar, pixels: a tenth of the width of a page's map.
const BAR_PX: f64 = 56.0;

/// How a map is framed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Framing {
    /// Its rectangle.
    pub(crate) rect: Rect,
    /// What half of its width spans, nautical miles.
    pub(crate) range_nm: f64,
    /// The aircraft stands below the middle when the way ahead is up.
    pub(crate) ahead: bool,
}

impl Framing {
    /// A map in `rect` whose scale bar carries `scale_nm`.
    pub(crate) fn of_scale(rect: Rect, scale_nm: f64) -> Self {
        Self {
            rect,
            range_nm: scale_nm * f64::from(rect.w) / (2.0 * BAR_PX),
            ahead: false,
        }
    }

    /// The range its scale bar carries, nautical miles.
    fn scale_nm(&self) -> f64 {
        nearest_range(self.range_nm * 2.0 * BAR_PX / f64::from(self.rect.w))
    }
}

/// Which way is up now, true, and whether that is north. Above `scale_nm` the pilot may
/// want north.
fn upward(suite: &Suite, look: &MapLook, scale_nm: f64) -> (f64, bool) {
    let setup = &suite.settings.map;
    let Some(fix) = suite.flight.last_fix else {
        return (0.0, true);
    };
    let north = look.turned_north;
    if north.unwrap_or_else(|| north_is_set(suite, scale_nm)) {
        return (0.0, true);
    }
    let course = suite.fms.guidance.map(|g| g.course_deg);
    let course = course.filter(|_| setup.orientation == MapOrientation::CourseUp);
    let slow = fix.ground_speed_kt < 5.0;
    let heading = suite.sensed.attitude.and_then(|a| a.heading_deg);
    let variation = suite.flight.variation_deg;
    let up = match (course, slow, heading) {
        (Some(course), _, _) => course,
        // A track is meaningless while standing.
        (None, true, Some(heading)) => heading + variation,
        _ => fix.track_deg,
    };
    (wrap_360(up), false)
}

/// What is up on a map that is turned as the map page is, true.
pub(crate) fn up(suite: &Suite, look: &MapLook, framing: Framing) -> f64 {
    upward(suite, look, framing.scale_nm()).0
}

/// The projection of a map that follows the aircraft, or looks where it was dragged to.
/// Without a position it stays where the aircraft was last known to be.
pub(crate) fn frame(suite: &Suite, look: &MapLook, framing: Framing) -> Option<MapProjection> {
    let here = suite.flight.last_fix.map(|fix| fix.at);
    let (up, north) = upward(suite, look, framing.scale_nm());
    let centre = match (look.centre, here) {
        (Some(centre), _) => centre,
        (None, Some(here)) if framing.ahead && !north => {
            let rect = framing.rect;
            let below = rect.h * (AHEAD - 0.5);
            here.moved(up, framing.range_nm * f64::from(below / (rect.w / 2.0)))
        }
        (None, Some(here)) => here,
        (None, None) => return None,
    };
    Some(looking_at(centre, up, framing))
}

/// The projection of a map that looks at `centre`.
pub(crate) fn looking_at(centre: LatLon, up_true_deg: f64, framing: Framing) -> MapProjection {
    let rect = framing.rect;
    let metres = framing.range_nm * METRES_PER_NM;
    MapProjection {
        lat_deg: centre.lat_deg,
        lon_deg: centre.lon_deg,
        zoom: MapProjection::zoom_for(centre.lat_deg, metres, f64::from(rect.w) / 2.0),
        up_true_deg,
        rect,
    }
}

/// Whether a map or a chart coloured by `mode` is drawn for the night now. By itself it is
/// between seven in the evening and six by the sun where the aircraft is.
pub(crate) fn night(suite: &Suite, mode: ColourMode) -> bool {
    match mode {
        ColourMode::Day => false,
        ColourMode::Night => true,
        ColourMode::Auto => {
            let here = suite.sensed.utc_s.zip(suite.sensed.gps);
            here.is_some_and(|(utc_s, fix)| {
                let hour = (utc_s / 3_600.0 + fix.at.lon_deg / 15.0).rem_euclid(24.0);
                !(6.0..19.0).contains(&hour)
            })
        }
    }
}

/// The picture of the ground beneath a map, as the map is set up.
pub(crate) fn ground(view: &View<'_>, id: &str, projection: MapProjection) -> MapView {
    let mut detail = Shows::on(view, &projection).ground_parts();
    // The page letters the taxiways itself when the database has their names.
    detail.taxiway_names &= !view.cache.around.has_taxiway_names();
    MapView {
        id: id.to_owned(),
        rect: projection.rect,
        content: MapContent::TopDown(TopDownView { projection, detail }),
    }
}

/// The same with nothing but waters, borders and towns on black, which leaves the colours to
/// what is drawn over it.
pub(crate) fn bare_ground(view: &View<'_>, id: &str, projection: MapProjection) -> MapView {
    let mut bare = ground(view, id, projection);
    if let MapContent::TopDown(TopDownView { detail, .. }) = &mut bare.content {
        detail.topography = false;
        detail.roads = false;
    }
    bare
}

/// A range as it is written.
pub(crate) fn range_text(nm: f64) -> String {
    if nm <= 0.0 {
        "0".to_owned()
    } else if nm < 1.0 {
        format!("{nm:.2}")
    } else if nm < 10.0 {
        format!("{nm:.1}")
    } else {
        format!("{nm:.0}")
    }
}

/// What stands round a map with a range of its own, whose keys do `zooms`.
pub(crate) fn chrome_of(
    ui: &mut Ui<'_, '_, Act>,
    view: &View<'_>,
    map: &MapProjection,
    zooms: [Act; 2],
) {
    north_arrow(ui, map);
    scale(ui, map, Shows::on(view, map).ground(), 0.0);
    let zooms = view.suite.settings.display.zoom_buttons.then_some(zooms);
    keys::strip(ui, map.rect, zooms, None);
}

/// What stands round a map: its frame is drawn over every symbol.
pub(crate) fn chrome(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, map: &MapProjection) {
    let rect = map.rect;
    north_arrow(ui, map);
    // A chart is not turned: there the arrow only shows where north is.
    if view.state.page != Page::Charts {
        ui.hit(arrow(map), Act::Map(MapAct::ToggleNorth));
    }
    let ground = Shows::on(view, map).ground();
    scale(ui, map, ground, super::features::strip_h(view));
    let zooms = [1, -1].map(|steps| Act::Map(MapAct::Zoom(steps)));
    let zooms = view.suite.settings.display.zoom_buttons.then_some(zooms);
    let moved = view.state.map.centre.is_some();
    keys::strip(ui, rect, zooms, moved.then_some(Act::Map(MapAct::Recentre)));
}

/// Where the arrow to true north is.
fn arrow(map: &MapProjection) -> Rect {
    Rect::centred(pt(map.rect.x + 27.0, map.rect.y + 28.0), 46.0, 46.0)
}

/// The arrow to true north. It stands on a disc while north is up.
fn north_arrow(ui: &mut Ui<'_, '_, Act>, map: &MapProjection) {
    const DISC: Rgba8 = Rgba8::rgba(24, 44, 84, 200);
    let at = arrow(map).centre();
    if map.up_true_deg.abs() < f64::EPSILON {
        ui.canvas.disc(at, 22.0, DISC);
        ui.canvas.ring(at, 22.0, 1.5, Theme::EDGE);
    }
    ui.canvas.placed(at, map.screen_angle(0.0), |c| {
        let shape = [
            pt(0.0, -18.0),
            pt(11.5, 14.0),
            pt(0.0, 8.0),
            pt(-11.5, 14.0),
        ];
        c.edged_polygon(&shape, Theme::WHITE, 2.0, Theme::BLACK);
        c.text(pt(0.0, 2.0), bold(8.5, Theme::BLACK), "N");
    });
}

/// The range a map is set to, nautical miles: what its scale bar spans.
pub(crate) fn scale_nm(map: &MapProjection) -> f64 {
    nearest_range(BAR_PX * map.metres_per_pixel() / METRES_PER_NM)
}

/// The range, and a bar that spans as much of the ground as it says, in the lower right of a
/// map of whose foot `foot` pixels are taken.
pub(crate) fn scale(ui: &mut Ui<'_, '_, Act>, map: &MapProjection, ground: Ground, foot: f32) {
    let px_per_nm = METRES_PER_NM / map.metres_per_pixel();
    let range = scale_nm(map);
    let long = (range * px_per_nm) as f32;
    let (number, unit) = scale_text(range);
    let (ink, edge) = (ground.ink(), (1.4, ground.edge()));
    let (right, y) = (map.rect.right() - 9.0, map.rect.bottom() - foot - 7.0);
    let small = bold(8.5, ink).right();
    let wide = ui.canvas.width(small, unit);
    ui.canvas
        .rimmed_text(pt(right - 1.0, y - 10.5), small, edge, unit);
    let at = pt(right - wide - 2.5, y - 12.5);
    ui.canvas
        .rimmed_text(at, bold(14.0, ink).right(), edge, &number);
    let left = right - long;
    let bar = [
        pt(left, y - 5.0),
        pt(left, y),
        pt(right, y),
        pt(right, y - 5.0),
    ];
    ui.canvas.path(&bar, 4.6, ground.edge());
    ui.canvas.path(&bar, 2.0, ink);
}

/// A range as the scale bar carries it: the closest are in feet.
pub(crate) fn scale_text(nm: f64) -> (String, &'static str) {
    if nm < 0.15 {
        (format!("{:.0}", nm * FEET_PER_NM), "FT")
    } else {
        (nm.to_string(), "NM")
    }
}

/// The compass arc over a map whose way ahead is up.
pub(crate) fn compass_arc(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, map: &MapProjection) {
    const BLUE: Rgba8 = Rgba8::rgb(28, 64, 152);
    let suite = view.suite;
    let Some(fix) = suite.sensed.gps else { return };
    let centre = map.project(fix.at.lat_deg, fix.at.lon_deg);
    let radius = (map.rect.w * 0.42).min(centre.y - map.rect.y - 34.0);
    if map.up_true_deg.abs() < f64::EPSILON || radius < 60.0 {
        return;
    }
    let variation = suite.flight.variation_deg;
    let ground = Shows::on(view, map).ground();
    let ink = match ground {
        Ground::Coloured => {
            let shade = Theme::SHADE;
            ui.canvas.arc(centre, radius, [-1.05, 2.1], 3.5, shade);
            Theme::WHITE
        }
        Ground::White => BLUE,
    };
    let edge = (1.2, ground.edge());
    ui.canvas.arc(centre, radius, [-1.05, 2.1], 1.5, ink);
    for step in 0..72_u8 {
        let magnetic = f64::from(step) * 5.0;
        let angle = map.screen_angle(magnetic + variation);
        let turned = angle.sin().atan2(angle.cos());
        if turned.abs() > 1.05 {
            continue;
        }
        let long = if step % 2 == 0 { 9.0 } else { 5.0 };
        let mark = |r: f32| polar(centre, r, turned);
        ui.canvas.line(mark(radius), mark(radius - long), 1.5, ink);
        if step % 2 == 0 {
            let text = match step / 2 {
                0 => "N".to_owned(),
                9 => "E".to_owned(),
                18 => "S".to_owned(),
                27 => "W".to_owned(),
                tens => tens.to_string(),
            };
            let at = mark(radius - 19.0);
            ui.canvas.rimmed_text(at, bold(11.0, ink), edge, &text);
        }
    }
    let up = compass(map.up_true_deg - variation);
    course_up(ui, pt(centre.x, centre.y - radius), &up);
    if view.state.heading_drawn(view.now_s) {
        heading_line(ui, suite, map, (centre, radius), ink);
    }
}

/// The course that is up, in a box whose point is at `tip` on the arc.
fn course_up(ui: &mut Ui<'_, '_, Act>, tip: Point, course: &str) {
    let c = &mut *ui.canvas;
    let (half, foot, top) = (28.0, tip.y - 8.0, tip.y - 29.0);
    let plate = Rect::new(tip.x - half, top, half * 2.0, foot - top);
    c.fill(plate, Theme::DARK_SHADE);
    let edge = [
        pt(plate.x, foot - 9.0),
        pt(plate.x, foot),
        pt(tip.x - 6.0, foot),
        tip,
        pt(tip.x + 6.0, foot),
        pt(plate.right(), foot),
        pt(plate.right(), foot - 9.0),
    ];
    c.path(&edge, 3.2, Theme::BLACK);
    c.path(&edge, 1.6, Theme::WHITE);
    let runs = [
        (bold(13.0, Theme::WHITE), course),
        (bold(8.5, Theme::WHITE), "°M"),
    ];
    let at = pt(tip.x, plate.centre().y);
    c.runs(at, sim_glass::Align::Centre, &runs);
}

/// The heading as a dashed line, where the wind turns the nose from the track.
fn heading_line(
    ui: &mut Ui<'_, '_, Act>,
    suite: &Suite,
    map: &MapProjection,
    (centre, radius): (Point, f32),
    ink: Rgba8,
) {
    let heading = suite.sensed.attitude.and_then(|a| a.heading_deg);
    let Some(heading) = heading else { return };
    let angle = map.screen_angle(heading + suite.flight.variation_deg);
    let turned = angle.sin().atan2(angle.cos());
    if turned.abs() < 0.035 || turned.abs() > 1.05 {
        return;
    }
    let ends = [polar(centre, 24.0, turned), polar(centre, radius, turned)];
    dashed(ui.canvas, &ends, 1.5, ink);
}
