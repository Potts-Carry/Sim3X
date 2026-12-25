//! A place where a sign is drawn from measures of its own.

use sim_glass::{Canvas, Point, Rgba8, pt};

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
}
