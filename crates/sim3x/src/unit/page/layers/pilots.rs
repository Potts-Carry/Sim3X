//! The signs of what pilots report, drawn as pages 209 and 210 of the pilot's guide have them:
//! each measure is a share of the radius of the disc a sign stands on.

use sim_glass::{Canvas, MapProjection, Point, Rgba8, Theme, polar, pt};

use sim3x_avionics::sensed::{Intensity, PilotReport, Reported, SkyCover};

/// Radius of the disc on the map, pixels. Page 209 shows a lit one of 16.7, and what is lit is
/// an eighth larger there.
const DISC_PX: f32 = 15.0;
/// Most reports drawn at once.
const REPORTS: usize = 150;

const NONE: Rgba8 = Rgba8::rgb(62, 117, 182);
const LIGHT: Rgba8 = Rgba8::rgb(110, 186, 72);
const MODERATE: Rgba8 = Rgba8::rgb(243, 148, 40);
const SEVERE: Rgba8 = Rgba8::rgb(236, 85, 43);
/// The edge that sets a disc off from a dark map.
const EDGE: Rgba8 = Rgba8::rgb(120, 124, 128);

/// The width of most strokes, and of the bowl of ice.
const THIN: f32 = 0.145;
const THICK: f32 = 0.2;

/// What pilots reported.
pub(crate) fn pilot_reports(c: &mut Canvas<'_>, map: &MapProjection, reports: &[PilotReport]) {
    let shown = map.rect.inset(DISC_PX);
    let placed = reports
        .iter()
        .map(|report| (map.project(report.at.lat_deg, report.at.lon_deg), report));
    for (at, report) in placed.filter(|(at, _)| shown.contains(*at)).take(REPORTS) {
        pilot_report(c, (at, DISC_PX), report.of);
    }
}

/// What a pilot reported, on a black disc of a radius.
pub(crate) fn pilot_report(c: &mut Canvas<'_>, (at, radius): (Point, f32), of: Reported) {
    c.disc(at, radius, EDGE);
    c.disc(at, radius - 1.0, Theme::BLACK);
    pilot_sign(c, (at, radius), of);
}

/// The sign alone, as large as it is on a disc of a radius.
pub(crate) fn pilot_sign(c: &mut Canvas<'_>, (at, radius): (Point, f32), of: Reported) {
    let mut sign = Sign { c, at, radius };
    match of {
        Reported::Icing(Intensity::Negligible) | Reported::Turbulence(Intensity::Negligible) => {
            sign.ring([0.465, 0.255], NONE);
            sign.stroke(&[[-0.6, 0.6], [0.6, -0.6]], THICK, NONE);
        }
        Reported::Icing(how) => ice(&mut sign, how),
        Reported::Sky(cover) => sky(&mut sign, cover),
        Reported::Turbulence(how) => bumps(&mut sign, how),
    }
}

/// Draws in shares of the radius of the disc, from its middle.
struct Sign<'c, 'f> {
    c: &'c mut Canvas<'f>,
    at: Point,
    radius: f32,
}

impl Sign<'_, '_> {
    fn place(&self, [x, y]: [f32; 2]) -> Point {
        pt(self.at.x + x * self.radius, self.at.y + y * self.radius)
    }

    fn stroke(&mut self, points: &[[f32; 2]], width: f32, colour: Rgba8) {
        let points: Vec<Point> = points.iter().map(|point| self.place(*point)).collect();
        self.c.path(&points, width * self.radius, colour);
    }

    fn closed(&mut self, points: &[[f32; 2]], width: f32, colour: Rgba8) {
        let points: Vec<Point> = points.iter().map(|point| self.place(*point)).collect();
        self.c.outline(&points, width * self.radius, colour);
    }

    fn filled(&mut self, points: &[[f32; 2]], colour: Rgba8) {
        let points: Vec<Point> = points.iter().map(|point| self.place(*point)).collect();
        self.c.polygon(&points, colour);
    }

    fn ring(&mut self, [radius, width]: [f32; 2], colour: Rgba8) {
        let [radius, width] = [radius, width].map(|share| share * self.radius);
        self.c.ring(self.at, radius, width, colour);
    }

    fn disc(&mut self, radius: f32, colour: Rgba8) {
        self.c.disc(self.at, radius * self.radius, colour);
    }
}

const fn colour(how: Intensity) -> Rgba8 {
    match how {
        Intensity::Negligible => NONE,
        Intensity::Trace | Intensity::TraceToLight | Intensity::Light => LIGHT,
        Intensity::LightToModerate | Intensity::Moderate => MODERATE,
        Intensity::ModerateToSevere | Intensity::Severe | Intensity::Extreme => SEVERE,
    }
}

/// A bowl with teeth, the more the heavier the ice. Those of the full degrees reach out of a
/// bowl that is less deep.
fn ice(sign: &mut Sign<'_, '_>, how: Intensity) {
    let paint = colour(how);
    let (teeth, width, through): (&[f32], f32, bool) = match how {
        Intensity::Trace => (&[], THICK, false),
        Intensity::TraceToLight => (&[0.0], THICK, false),
        Intensity::Light => (&[0.0], THICK, true),
        Intensity::LightToModerate => (&[-0.155, 0.155], THIN, false),
        Intensity::Moderate => (&[-0.155, 0.155], THIN, true),
        Intensity::ModerateToSevere => (&[-0.222, 0.0, 0.222], 0.1, false),
        _ => (&[-0.222, 0.0, 0.222], 0.1, true),
    };
    let up = if through { 0.195 } else { 0.0 };
    let bowl = [
        [-0.5, -0.53],
        [-0.5, 0.33 - up],
        [-0.42, 0.43 - up],
        [-0.2, 0.5 - up],
        [0.0, 0.515 - up],
        [0.2, 0.5 - up],
        [0.42, 0.43 - up],
        [0.5, 0.33 - up],
        [0.5, -0.53],
    ];
    sign.stroke(&bowl, THICK, paint);
    // The teeth of a moderate degree are as high as the bowl, those of the other two lower.
    let low = matches!(
        how,
        Intensity::Light | Intensity::Severe | Intensity::Extreme
    );
    let top = if low { -0.29 } else { -0.52 };
    let foot = if through { 0.6 } else { 0.5 };
    for x in teeth {
        sign.stroke(&[[*x, top], [*x, foot]], width, paint);
    }
}

fn sky(sign: &mut Sign<'_, '_>, cover: SkyCover) {
    /// Middle and width of the ring of all but the last.
    const RING: [f32; 2] = [0.495, THIN];
    match cover {
        SkyCover::Unknown => sign.ring(RING, NONE),
        SkyCover::Clear => sign.ring(RING, LIGHT),
        SkyCover::Few => {
            sign.ring(RING, LIGHT);
            sign.stroke(&[[0.0, -0.5], [0.0, 0.5]], THIN, LIGHT);
        }
        SkyCover::Scattered => {
            sign.ring(RING, MODERATE);
            let half: Vec<[f32; 2]> = (0..=12_u8)
                .map(|step| {
                    let angle = f32::from(step) / 12.0 * std::f32::consts::PI;
                    let Point { x, y } = polar(pt(0.0, 0.0), RING[0], angle);
                    [x, y]
                })
                .collect();
            sign.filled(&half, MODERATE);
        }
        SkyCover::Broken => sign.disc(0.57, MODERATE),
        SkyCover::Overcast => sign.disc(0.59, SEVERE),
        SkyCover::InCloud => {
            sign.ring([0.49, THICK], SEVERE);
            for side in [-0.34_f32, 0.34] {
                sign.stroke(&[[-side, -0.34], [side, 0.34]], THICK, SEVERE);
            }
        }
    }
}

/// Peaks, the more and the fuller the worse the turbulence. Those of the full degrees have
/// feet that point inward.
fn bumps(sign: &mut Sign<'_, '_>, how: Intensity) {
    /// Half the width of a peak, and how far from the middle its feet end.
    const HALF: f32 = 0.495;
    const FEET: f32 = 0.2;
    let paint = colour(how);
    let peak = |top: f32, base: f32| [[-HALF, base], [0.0, top], [HALF, base]];
    let footed = |top: f32, base: f32| {
        let [left, tip, right] = peak(top, base);
        [[-FEET, base], left, tip, right, [FEET, base]]
    };
    let [high, low] = [peak(-0.55, 0.44), peak(-0.065, 0.435)];
    let two = matches!(
        how,
        Intensity::ModerateToSevere | Intensity::Severe | Intensity::Extreme
    );
    if two {
        sign.stroke(&peak(-0.56, -0.06), THIN, paint);
    }
    match how {
        Intensity::LightToModerate => sign.closed(&high, THIN, paint),
        Intensity::Moderate => sign.stroke(&footed(-0.55, 0.44), THIN, paint),
        Intensity::ModerateToSevere => sign.closed(&low, THIN, paint),
        Intensity::Severe => sign.stroke(&footed(-0.065, 0.435), THIN, paint),
        Intensity::Extreme => {
            sign.filled(&low, paint);
            sign.closed(&low, THIN, paint);
        }
        _ => sign.stroke(&high, THIN, paint),
    }
}
