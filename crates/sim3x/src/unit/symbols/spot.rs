//! A place where a sign is drawn from measures of its own.

use std::f32::consts::TAU;

use sim_glass::{Canvas, Point, Rgba8, polar, pt};

/// Where a sign is drawn, and how large.
#[derive(Clone, Copy)]
pub(crate) struct Spot {
    pub(crate) at: Point,
    pub(crate) scale: f32,
}

impl Spot {
    pub(crate) fn to(self, x: f32, y: f32) -> Point {
        pt(self.at.x + x * self.scale, self.at.y + y * self.scale)
    }

    pub(crate) fn fill<const N: usize>(
        self,
        c: &mut Canvas<'_>,
        colour: Rgba8,
        places: [[f32; 2]; N],
    ) {
        c.polygon(&places.map(|[x, y]| self.to(x, y)), colour);
    }

    pub(crate) fn line<const N: usize>(
        self,
        c: &mut Canvas<'_>,
        (wide, colour): (f32, Rgba8),
        places: [[f32; 2]; N],
    ) {
        c.path(
            &places.map(|[x, y]| self.to(x, y)),
            wide * self.scale,
            colour,
        );
    }

    pub(crate) fn disc(self, c: &mut Canvas<'_>, colour: Rgba8, [x, y, radius]: [f32; 3]) {
        c.disc(self.to(x, y), radius * self.scale, colour);
    }
    pub(crate) fn oval(
        self,
        c: &mut Canvas<'_>,
        colour: Rgba8,
        [x, y]: [f32; 2],
        [half, tall]: [f32; 2],
    ) {
        let places = core::array::from_fn::<[f32; 2], 28, _>(|place| {
            let (sin, cos) = (place as f32 / 28.0 * TAU).sin_cos();
            [x + cos * half, y + sin * tall]
        });
        self.fill(c, colour, places);
    }

    /// An arc from `start` through `sweep`, both degrees clockwise from straight up.
    pub(crate) fn arc(
        self,
        c: &mut Canvas<'_>,
        (wide, colour): (f32, Rgba8),
        [x, y, radius]: [f32; 3],
        turned: [f32; 2],
    ) {
        let turned = turned.map(f32::to_radians);
        let [radius, wide] = [radius, wide].map(|size| size * self.scale);
        c.arc(self.to(x, y), radius, turned, wide, colour);
    }

    /// What a straight cut leaves of a disc between two places of its edge, degrees clockwise
    /// from straight up.
    pub(crate) fn cut(
        self,
        c: &mut Canvas<'_>,
        colour: Rgba8,
        [x, y, radius]: [f32; 3],
        [from, to]: [f32; 2],
    ) {
        let middle = self.to(x, y);
        let edge = core::array::from_fn::<Point, 20, _>(|place| {
            let along = from + (to - from) * place as f32 / 19.0;
            polar(middle, radius * self.scale, along.to_radians())
        });
        c.polygon(&edge, colour);
    }

    /// A rectangle from its corner at the upper left to that at the lower right.
    pub(crate) fn plate(self, c: &mut Canvas<'_>, colour: Rgba8, [x, y, right, low]: [f32; 4]) {
        self.fill(c, colour, [[x, y], [right, y], [right, low], [x, low]]);
    }
}
