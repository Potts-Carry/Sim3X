//! The compass arc over a map whose way ahead is up.

use sim_glass::{Canvas, MapProjection, PageCaps, Point, Rgba8, Text, Theme, Ui, polar, pt};

use sim3x_avionics::Suite;

use super::super::super::View;
use super::super::super::act::Act;
use super::super::super::detail::Shows;
use super::super::super::forms::rimmed_measured;
use super::super::super::style::{bold, compass};
use super::super::super::symbols::Ground;
use super::dashed;

/// How far the arc reaches to either side of the way ahead, radians.
const REACH: f32 = 1.05;
/// Length of its marks, pixels.
const MARK_PX: f32 = 10.0;
/// The numbers stand this far inside it.
const NUMBER_IN_PX: f32 = 27.5;
/// The course over it takes this much room.
const OVER_PX: f32 = 40.0;
/// From this radius on each ten degrees have their number, on a smaller arc each thirty.
const NUMBERED_PX: f32 = 320.0;
/// Width of its line, and of the edge on either side of it.
const LINE_PX: f32 = 2.0;
const EDGE_PX: f32 = 1.6;

/// What the arc is drawn in: its colour and that of its edge.
const fn colours(ground: Ground) -> [Rgba8; 2] {
    match ground {
        Ground::Coloured => [Theme::WHITE, Theme::BLACK],
        Ground::White => [Rgba8::rgb(154, 215, 216), Rgba8::rgb(39, 53, 120)],
    }
}

/// `line` with an edge.
fn stroke(c: &mut Canvas<'_>, line: &[Point], [ink, edge]: [Rgba8; 2]) {
    c.path(line, LINE_PX + 2.0 * EDGE_PX, edge);
    c.path(line, LINE_PX, ink);
}

/// How the direction so many tens of degrees from north is written.
fn written(tens: u8) -> String {
    match tens {
        0 => "N".to_owned(),
        9 => "E".to_owned(),
        18 => "S".to_owned(),
        27 => "W".to_owned(),
        _ => tens.to_string(),
    }
}

/// The compass arc round the aircraft, with the course that is up over it.
pub(crate) fn compass_arc(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, map: &MapProjection) {
    let suite = view.suite;
    let Some(fix) = suite.sensed.gps else { return };
    let centre = map.project(fix.at.lat_deg, fix.at.lon_deg);
    let radius = (map.rect.w * 0.42).min(centre.y - map.rect.y - OVER_PX);
    if map.up_true_deg.abs() < f64::EPSILON || radius < 60.0 {
        return;
    }
    let variation = suite.flight.variation_deg;
    let colours = colours(Shows::on(view, map).ground());
    let [ink, edge] = colours;
    let sweep = [-REACH, 2.0 * REACH];
    let c = &mut *ui.canvas;
    c.arc(centre, radius, sweep, LINE_PX + 2.0 * EDGE_PX, edge);
    let tens = (0..36_u8).filter_map(|tens| {
        let angle = map.screen_angle(f64::from(tens) * 10.0 + variation);
        let turned = angle.sin().atan2(angle.cos());
        (turned.abs() <= REACH).then_some((tens, turned))
    });
    let tens: Vec<_> = tens.collect();
    for (_, turned) in &tens {
        let ends = [radius, radius - MARK_PX].map(|r| polar(centre, r, *turned));
        stroke(c, &ends, colours);
    }
    c.arc(centre, radius, sweep, LINE_PX, ink);
    let style = bold(PageCaps::TITLE, ink);
    for (tens, turned) in tens {
        if tens % 3 == 0 || radius >= NUMBERED_PX {
            let at = polar(centre, radius - NUMBER_IN_PX, turned);
            c.rimmed_text(at, style, (EDGE_PX, edge), &written(tens));
        }
    }
    let up = compass(map.up_true_deg - variation);
    course_up(ui, pt(centre.x, centre.y - radius), &up, (style, edge));
    if view.state.heading_drawn(view.now_s) {
        heading_line(ui, suite, map, (centre, radius), ink);
    }
}

/// The course that is up, over a bracket whose point is at `tip` on the arc.
fn course_up(ui: &mut Ui<'_, '_, Act>, tip: Point, course: &str, (style, edge): (Text, Rgba8)) {
    const HALF: f32 = 33.5;
    let foot = tip.y - 11.5;
    let bracket = [
        pt(tip.x - HALF, foot - 11.5),
        pt(tip.x - HALF, foot),
        pt(tip.x - 9.5, foot),
        pt(tip.x, tip.y - 2.0),
        pt(tip.x + 9.5, foot),
        pt(tip.x + HALF, foot),
        pt(tip.x + HALF, foot - 11.5),
    ];
    stroke(ui.canvas, &bracket, [style.colour, edge]);
    let unit = ui.canvas.width(style.sized(PageCaps::UNIT), "M") + 1.0;
    let whole = ui.canvas.width(style, course) + unit;
    let right = pt(tip.x + whole / 2.0, tip.y - 27.0);
    rimmed_measured(ui, right, style, (EDGE_PX, edge), (course, "°M"));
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
    if turned.abs() < 0.035 || turned.abs() > REACH {
        return;
    }
    let ends = [polar(centre, 24.0, turned), polar(centre, radius, turned)];
    dashed(ui.canvas, &ends, 1.5, ink);
}
