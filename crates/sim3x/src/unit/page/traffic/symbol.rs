//! The symbols of other aircraft and of vehicles.

use sim_glass::{Canvas, PageCaps, Point, Rect, Rgba8, Text, Theme, polar, pt};

use sim3x_avionics::suite::hazards::{Threat, TrafficTrack};

use super::super::super::style::bold;
use super::super::super::symbols;
use super::super::chart_frame::dashed;

/// What stands on the ground.
const GROUND: Rgba8 = Rgba8::rgb(190, 108, 40);
/// The vectors of how traffic moves seen from the aircraft.
pub(super) const RELATIVE: Rgba8 = Rgba8::rgb(64, 214, 92);
/// The half of a symbol off the scale that is not lit.
const UNLIT: Rgba8 = Rgba8::rgb(72, 76, 82);
/// Aircraft that one scene has room for, each with its name, its trend and its vector.
pub(super) const IN_SCENE: usize = 40;
/// Half the size of a symbol, pixels: the same on the maps and on the page of the traffic.
pub(super) const SIZE: f32 = 8.0;
/// From the middle of a symbol of size one to where its absolute vector ends.
const VECTOR_END: f32 = 5.3;
/// The disc of an alert, and the one behind the aircraft that is picked out, by the size of
/// the symbol. The first is as large with an arrowhead in it as without.
const ALERT_DISC: f32 = 1.2;
const CHOSEN_DISC: f32 = 2.6;
/// How much larger the sign of a vehicle is than that of an aircraft.
const VEHICLE: f32 = 1.25;
/// The line round a symbol and those of its trend, pixels: as thin as in the guide's full size
/// figure of a map, p. 248, where the dark inside and the edge carry the sign.
const LINE_PX: f32 = 1.3;
/// Rate from which on a climb or descent is told, feet per minute.
const TREND_FPM: f64 = 500.0;

/// The line that says where traffic goes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Vector {
    /// Along its track over the ground.
    Absolute,
    /// To where it will stand seen from the aircraft.
    Relative(Point),
}

/// How one aircraft is shown.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Mark<'a> {
    pub(crate) track: &'a TrafficTrack,
    /// Half the size of the symbol, pixels.
    pub(crate) size: f32,
    /// Where its track points on the screen, when it tells it.
    pub(crate) turned_rad: Option<f32>,
    pub(crate) vector: Option<Vector>,
    /// Its relative altitude and trend are written beside it.
    pub(crate) label: bool,
    /// Its name is written beneath it.
    pub(crate) ident: bool,
    /// The pilot has picked it out.
    pub(crate) chosen: bool,
    /// It is farther away than what is shown: this is only its direction.
    pub(crate) off_scale: bool,
    /// It stands on a map or in a small window, whose letters are smaller.
    pub(crate) small: bool,
}

impl Mark<'_> {
    /// The heights of the letters of its altitude and of its name.
    const fn caps(&self) -> [f32; 2] {
        if self.small {
            [PageCaps::SMALL, PageCaps::UNIT]
        } else {
            [PageCaps::LABEL, PageCaps::SMALL]
        }
    }
}

/// Draws an aircraft at `place`. The sign, its letters and its vector go from one whole
/// pixel to the next together: thin lines that lie between pixels in one place and on them
/// in the next would change their look all the time while it moves. Names of points are not
/// placed so: in the guide's full size figure of a map, p. 142, the feet of 25 of them lie at
/// every fraction of a pixel, while the letters beside its traffic lie on whole ones, p. 237.
pub(crate) fn draw(c: &mut Canvas<'_>, place: Point, mark: &Mark<'_>) {
    let at = pt(place.x.floor() + 0.5, place.y.floor() + 0.5);
    let vector_to = |to: Point| pt(to.x + at.x - place.x, to.y + at.y - place.y);
    let mark = &Mark {
        vector: mark.vector.map(|vector| match vector {
            Vector::Relative(to) => Vector::Relative(vector_to(to)),
            Vector::Absolute => vector,
        }),
        ..*mark
    };
    let colour = colour(mark);
    if mark.chosen {
        c.disc(at, mark.size * CHOSEN_DISC + 1.5, Theme::BLACK);
        c.disc(at, mark.size * CHOSEN_DISC, Theme::WHITE);
    }
    vector(c, at, mark, colour);
    shape(c, at, mark);
    words(c, at, mark, colour);
}

/// The symbol itself.
fn shape(c: &mut Canvas<'_>, at: Point, mark: &Mark<'_>) {
    let threat = mark.track.threat;
    let colour = colour(mark);
    if threat == Threat::Alert {
        alert(c, at, mark);
    } else if mark.track.traffic.vehicle {
        vehicle(c, at, mark, colour);
    } else {
        let body = body(at, mark.size, mark.turned_rad);
        let edge = symbols::edge_colour(colour);
        // One that is no concern is dark inside, so it shows over a chart full of lines.
        let inside = if threat == Threat::Near { colour } else { edge };
        c.outline(&body, LINE_PX + 2.0 * symbols::EDGE_PX, edge);
        c.edged_polygon(&body, inside, LINE_PX, colour);
    }
}

/// White with a dark edge on every ground, as the guide has it on a light chart, p. 248. It
/// has its own aircraft so on a white one too, p. 151.
const fn colour(mark: &Mark<'_>) -> Rgba8 {
    match mark.track.threat {
        Threat::Alert => Theme::YELLOW,
        Threat::Ground => GROUND,
        _ => Theme::WHITE,
    }
}

/// An arrowhead along the track, or a diamond when the track is not known.
fn body(at: Point, size: f32, turned_rad: Option<f32>) -> [Point; 4] {
    let Some(turned) = turned_rad else {
        return [
            pt(at.x, at.y - size),
            pt(at.x + size, at.y),
            pt(at.x, at.y + size),
            pt(at.x - size, at.y),
        ];
    };
    [
        (0.95, 0.0),
        (1.115, 2.404),
        (0.5, std::f32::consts::PI),
        (1.115, -2.404),
    ]
    .map(|(far, angle)| polar(at, size * far, turned + angle))
}

/// A yellow disc, with the arrowhead in it. Off the scale only its lower half is lit.
fn alert(c: &mut Canvas<'_>, at: Point, mark: &Mark<'_>) {
    let half = mark.size * ALERT_DISC;
    c.disc(at, half + symbols::EDGE_PX, Theme::BLACK);
    if mark.off_scale {
        c.disc(at, half, UNLIT);
        let lit: Vec<Point> = (0..=16_u8)
            .map(|step| {
                let angle =
                    std::f32::consts::FRAC_PI_3 + f32::from(step) / 16.0 * std::f32::consts::PI;
                polar(at, half, angle)
            })
            .collect();
        c.polygon(&lit, Theme::YELLOW);
    } else {
        c.disc(at, half, Theme::YELLOW);
    }
    if let Some(turned) = mark.turned_rad {
        let body = body(at, mark.size * 0.85, Some(turned));
        c.edged_polygon(&body, Theme::YELLOW, 1.6, Theme::BLACK);
    }
}

/// A box on wheels, pointed toward where it goes when that is known.
fn vehicle(c: &mut Canvas<'_>, at: Point, mark: &Mark<'_>, colour: Rgba8) {
    let s = mark.size * VEHICLE;
    let nose = if mark.turned_rad.is_some() { 1.25 } else { 0.8 };
    c.placed(at, mark.turned_rad.unwrap_or(0.0), |c| {
        let shell = [
            pt(-0.7 * s, 0.9 * s),
            pt(-0.7 * s, -0.7 * s),
            pt(0.0, -nose * s),
            pt(0.7 * s, -0.7 * s),
            pt(0.7 * s, 0.9 * s),
        ];
        // The wheels stand against the shell, so its edge goes beneath them.
        c.outline(&shell, 1.8 + 2.0 * symbols::EDGE_PX, Theme::BLACK);
        for (x, y) in [(-0.95, -0.4), (0.95, -0.4), (-0.95, 0.6), (0.95, 0.6)] {
            let wheel = Rect::centred(pt(x * s, y * s), s * 0.4, s * 0.5);
            c.fill(wheel, colour);
        }
        c.edged_polygon(&shell, Theme::BLACK, 1.8, colour);
    });
}

fn vector(c: &mut Canvas<'_>, at: Point, mark: &Mark<'_>, colour: Rgba8) {
    match (mark.vector, mark.turned_rad) {
        (Some(Vector::Absolute), Some(turned)) => {
            let from = polar(at, mark.size * 1.4, turned);
            let to = polar(at, mark.size * VECTOR_END, turned);
            symbols::line(c, [from, to], 1.8, colour);
        }
        (Some(Vector::Relative(to)), _) => {
            symbols::edge(c, &[at, to], 2.2, RELATIVE);
            dashed(c, &[at, to], 2.2, RELATIVE);
        }
        _ => {}
    }
}

/// Relative altitude in hundreds of feet, above the symbol of what is above; the trend
/// beside it; and the name beneath.
fn words(c: &mut Canvas<'_>, at: Point, mark: &Mark<'_>, colour: Rgba8) {
    // From the edge of the symbol to the letters, and from one line to the next.
    const GAP: [f32; 2] = [5.0, 4.0];
    let arrowhead = mark.turned_rad.is_some() && mark.track.threat != Threat::Alert;
    let reach = if arrowhead { 1.08 } else { 1.25 };
    let [altitude, name] = mark.caps();
    let out = mark.size * reach + GAP[0];
    let mut under = at.y + out;
    let hundreds = mark.track.above_ft.map(|above| (above / 100.0).round());
    if let Some(hundreds) = hundreds.filter(|_| mark.label) {
        let y = if hundreds >= 0.0 {
            at.y - out - altitude / 2.0
        } else {
            let y = under + altitude / 2.0;
            under += altitude + GAP[1];
            y
        };
        let told = format!("{hundreds:+03.0}");
        letters(c, pt(at.x, y), bold(altitude, colour), &told);
    }
    if mark.label && mark.track.traffic.vs_fpm.abs() >= TREND_FPM {
        let beside = pt(at.x + mark.size * 2.0, at.y);
        trend(c, beside, mark.track.traffic.vs_fpm > 0.0, colour);
    }
    if mark.ident {
        let at = pt(at.x, under + name / 2.0);
        let ident = &mark.track.traffic.ident;
        letters(c, at, bold(name, colour), ident);
    }
}

/// Letters round `middle`, beginning and standing on whole pixels, so that a sign looks the
/// same beside every aircraft. The digits of a height are in the middle and its `+` or `-`
/// stands out to the left. The edge keeps the vector that passes beneath off the letters.
fn letters(c: &mut Canvas<'_>, middle: Point, style: Text, text: &str) {
    let digits = text.trim_start_matches(['+', '-']);
    let right = middle.x + c.width(style, digits) / 2.0;
    let left = (right - c.width(style, text)).round();
    let foot = (middle.y + style.size / 2.0).round();
    let at = pt(left, foot - style.size / 2.0);
    symbols::letters(c, at, style.left(), text);
}

/// An arrow up or down.
fn trend(c: &mut Canvas<'_>, at: Point, climbs: bool, colour: Rgba8) {
    let up = if climbs { -1.0 } else { 1.0 };
    let tip = pt(at.x, at.y + up * 5.5);
    let head = [
        pt(at.x - 4.0, tip.y - up * 4.0),
        tip,
        pt(at.x + 4.0, tip.y - up * 4.0),
    ];
    let shaft = [pt(at.x, at.y - up * 5.5), tip];
    for part in [&shaft[..], &head] {
        symbols::edge(c, part, LINE_PX, colour);
    }
    c.path(&shaft, LINE_PX, colour);
    c.path(&head, LINE_PX, colour);
}
