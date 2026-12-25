//! The signs of obstacles. A map can have ten thousand of them, so they are made of a few
//! convex pieces: strokes with round ends would cost eight times as much.

use std::f32::consts::{FRAC_PI_3, FRAC_PI_4, PI};

use sim_glass::{Canvas, Point, Rect, Rgba8, polar, pt};

use sim3x_avionics::navdata::Obstacle;

use super::super::super::super::symbols::{EDGE_PX, edge_colour};

/// Obstacles higher than this above the ground have the tall sign, feet.
const TALL_FT: f64 = 1_000.0;
/// How wide the two sides of a sign are, pixels.
pub(super) const LINE_PX: f32 = 2.4;

/// How far from the top of a sign the rays of its light begin and end, pixels.
const RAYS_PX: [f32; 2] = [4.0, 8.0];

/// Whether two obstacles have the same sign.
pub(super) fn is_same(one: &Obstacle, other: &Obstacle) -> bool {
    let of = |obstacle: &Obstacle| (obstacle.height_ft > TALL_FT, obstacle.lighted);
    of(one) == of(other)
}

/// Half the width of a sign and its height without a light, pixels.
const fn size(tall: bool) -> [f32; 2] {
    if tall { [4.5, 21.0] } else { [6.0, 12.0] }
}

/// What the sign of `obstacle` covers with its foot at `foot`.
pub(crate) fn plate(foot: Point, obstacle: &Obstacle) -> Rect {
    let [half, high] = size(obstacle.height_ft > TALL_FT);
    let [_, rays] = RAYS_PX;
    let [half, high] = if obstacle.lighted {
        [half.max(rays), high + rays]
    } else {
        [half, high]
    };
    let [half, high] = [half + 1.0, high + 1.5];
    Rect::new(foot.x - half, foot.y - high, 2.0 * half, high + 2.0)
}

/// The pieces of a sign round its foot: those of its edge, and those over them.
#[derive(Debug, Default)]
struct Sign {
    edge: Vec<Vec<Point>>,
    lines: Vec<Vec<Point>>,
}

/// The signs: of what is low and of what is tall, each without a light and with one.
#[derive(Debug)]
pub(super) struct Signs([[Sign; 2]; 2]);

impl Signs {
    pub(super) fn new() -> Self {
        Self([false, true].map(|tall| [false, true].map(|lighted| Sign::new(tall, lighted))))
    }

    /// Draws the sign of `obstacle` with its foot at `foot`.
    pub(super) fn draw(&self, c: &mut Canvas<'_>, foot: Point, obstacle: &Obstacle, ink: Rgba8) {
        let Self([low, tall]) = self;
        let of = if obstacle.height_ft > TALL_FT {
            tall
        } else {
            low
        };
        let [dark, lighted] = of;
        let sign = if obstacle.lighted { lighted } else { dark };
        let there = |at: &Point| pt(foot.x + at.x, foot.y + at.y);
        let moved = |piece: &[Point]| -> Vec<Point> { piece.iter().map(there).collect() };
        for piece in &sign.edge {
            c.polygon(&moved(piece), edge_colour(ink));
        }
        for piece in &sign.lines {
            c.polygon(&moved(piece), ink);
        }
    }
}

impl Sign {
    /// A tent, or a mast when it is `tall`, with rays round its top when it is `lighted`.
    fn new(tall: bool, lighted: bool) -> Self {
        let [half, high] = size(tall);
        let top = pt(0.0, -high);
        let [left, right] = [-half, half].map(|x| pt(x, 0.0));
        let mut strokes = vec![
            ([left, top], LINE_PX, Start::Round),
            ([top, right], LINE_PX, Start::Hidden),
        ];
        if tall {
            let bar = -high * 0.42;
            strokes.push(([pt(-2.6, bar), pt(2.6, bar)], 1.9, Start::Round));
        }
        if lighted {
            let [from, to] = RAYS_PX;
            let rays = [-1.9_f32, -0.95, 0.0, 0.95, 1.9];
            let rays = rays.map(|ray| [polar(top, from, ray), polar(top, to, ray)]);
            strokes.extend(rays.map(|ray| (ray, 1.9, Start::Flat)));
        }
        let edge = strokes.iter().map(|([from, to], width, start)| {
            let out = if *start == Start::Flat { EDGE_PX } else { 0.0 };
            let long = (to.x - from.x).hypot(to.y - from.y).max(f32::EPSILON);
            let [back, down] = [to.x - from.x, to.y - from.y].map(|way| way * out / long);
            let line = [pt(from.x - back, from.y - down), *to];
            stroke(line, width / 2.0 + EDGE_PX, *start, &[1.0, -1.0])
        });
        // A line is too thin to show how round its ends are.
        let lines = strokes.iter();
        let lines = lines.map(|(line, width, start)| stroke(*line, width / 2.0, *start, &[0.0]));
        let dot = [0.0_f32, 1.0, 2.0, 3.0, 4.0, 5.0];
        let dot = dot.map(|corner| polar(pt(0.0, -1.0), 1.9, corner * FRAC_PI_3));
        Self {
            edge: edge.collect(),
            lines: lines.chain([dot.to_vec()]).collect(),
        }
    }
}

/// How a stroke begins. It always ends round.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Start {
    Round,
    /// Its edge goes round it all the same.
    Flat,
    /// In another stroke, where it is not seen.
    Hidden,
}

/// A stroke `half` a width to either side of the line between `from` and `to`. A round end
/// has its corners at these eighths of a turn from the way of the stroke.
fn stroke([from, to]: [Point; 2], half: f32, start: Start, round: &[f32]) -> Vec<Point> {
    let along = (to.x - from.x).atan2(from.y - to.y);
    let end = |at: Point, along: f32, round: &[f32]| {
        let corners = [2.0].into_iter().chain(round.iter().copied()).chain([-2.0]);
        let corners = corners.map(|step| polar(at, half, along + step * FRAC_PI_4));
        corners.collect::<Vec<Point>>()
    };
    let mut points = end(to, along, round);
    let near = if start == Start::Round { round } else { &[] };
    points.extend(end(from, along + PI, near));
    points
}
