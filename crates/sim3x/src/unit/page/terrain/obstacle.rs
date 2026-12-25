//! The obstacles on the maps.

use sim_glass::{Canvas, MapProjection, PageCaps, Point, Rect, Rgba8, Theme, pt};

use sim3x_avionics::navdata::Obstacle;

use super::super::super::View;
use super::super::super::detail::Shows;
use super::super::super::style::bold;
use super::super::layers::{Bands, Room};

/// Obstacles higher than this above the ground have the tall symbol, feet.
const TALL_FT: f64 = 1_000.0;
/// Obstacles one scene has room for.
const MOST: usize = 120;

/// The obstacles, coloured by how close their tops are to the aircraft's altitude, each
/// with the height of its top above the sea and above the ground. The highest find `room`
/// first.
pub(crate) fn draw(c: &mut Canvas<'_>, view: &View<'_>, map: &MapProjection, room: &mut Room) {
    let bands = Bands::of(view.suite);
    let ink = Shows::on(view, map).ground().ink();
    let shown = map.rect.inset(6.0);
    let near = view.cache.around.obstacles.iter();
    let near = near.map(|o| (o, map.project(o.at.lat_deg, o.at.lon_deg)));
    let near = near.filter(|(_, at)| shown.contains(*at)).take(MOST);
    let mut near: Vec<_> = near.collect();
    near.sort_by(|(a, _), (b, _)| b.top_msl_ft.total_cmp(&a.top_msl_ft));
    for (obstacle, at) in near {
        let colour = bands.and_then(|bands| bands.colour(obstacle.top_msl_ft));
        symbol(c, at, obstacle, colour.unwrap_or(ink));
        let text = format!("{:.0}({:.0})", obstacle.top_msl_ft, obstacle.height_ft);
        let style = bold(PageCaps::UNIT, ink);
        let wide = c.width(style, &text);
        c.text(place(at, height(obstacle), wide, room), style, &text);
    }
}

/// Where the heights of an obstacle at `foot`, whose symbol is `high`, stand: beneath it, or
/// beside or above it when something else is there. None goes without.
fn place(foot: Point, high: f32, wide: f32, room: &mut Room) -> Point {
    let beneath = pt(foot.x, foot.y + 9.0);
    let beside = wide / 2.0 + 13.0;
    let places = [
        beneath,
        pt(foot.x + beside, foot.y - 1.0),
        pt(foot.x - beside, foot.y - 1.0),
        pt(foot.x + beside, foot.y + 9.0),
        pt(foot.x - beside, foot.y + 9.0),
        pt(foot.x, foot.y - high - 7.0),
        pt(foot.x + beside, foot.y - 11.0),
        pt(foot.x - beside, foot.y - 11.0),
    ];
    let mut free = places.into_iter();
    let free = free.find(|at| room.take(Rect::centred(*at, wide, 9.0)));
    free.unwrap_or(beneath)
}

/// The outline of a symbol and what is dark between its feet, from its foot: page 219 of the
/// pilot's guide has them pixel by pixel.
type Shape = (&'static [[f32; 2]], [[f32; 2]; 3]);

const TENT: Shape = (
    &[
        [-1.2, -11.8],
        [1.2, -11.8],
        [7.2, -1.2],
        [6.4, -0.3],
        [-6.4, -0.3],
        [-7.2, -1.2],
    ],
    [[0.0, -7.6], [4.6, -0.2], [-4.6, -0.2]],
);
const MAST: Shape = (
    &[
        [-2.0, -20.5],
        [2.0, -20.5],
        [2.0, -11.0],
        [8.2, -1.2],
        [7.4, -0.4],
        [-7.4, -0.4],
        [-8.2, -1.2],
        [-2.0, -11.0],
    ],
    [[0.0, -6.7], [5.4, -0.3], [-5.4, -0.3]],
);
/// The rays round the top of what is lighted, those of one side: each from its inner to its
/// outer end, with its width. They stand round a point over the foot, `[tent, mast]`.
const RAYS: [([[f32; 2]; 2], f32); 3] = [
    ([[0.0, -2.5], [0.0, -7.5]], 2.0),
    ([[3.8, -2.5], [6.3, -6.0]], 1.7),
    ([[4.0, 0.0], [7.6, 3.0]], 1.4),
];
const RAYS_UP: [f32; 2] = [13.0, 21.0];
/// The dark edge.
const EDGE: f32 = 1.0;
/// How much larger the symbols are on this display than in the table: the one of page 218 is
/// 20 pixels wide, that of the table 16.
const SCALE: f32 = 1.27;

/// How high the symbol of an obstacle is, pixels.
fn height(obstacle: &Obstacle) -> f32 {
    let [low, high] = RAYS_UP;
    let up = if obstacle.height_ft > TALL_FT {
        high
    } else {
        low
    };
    SCALE * if obstacle.lighted { up + 8.5 } else { up }
}

/// A tent, or a mast when it is tall, with rays round its top when it is lighted.
fn symbol(c: &mut Canvas<'_>, foot: Point, obstacle: &Obstacle, colour: Rgba8) {
    let tall = obstacle.height_ft > TALL_FT;
    let (outline, dark) = if tall { MAST } else { TENT };
    let place = |[x, y]: [f32; 2]| pt(foot.x + x * SCALE, foot.y + y * SCALE);
    let outline: Vec<Point> = outline.iter().copied().map(place).collect();
    let [low, high] = RAYS_UP;
    let up = if tall { high } else { low };
    let rays = |c: &mut Canvas<'_>, wider: f32, colour: Rgba8| {
        for (ends, width) in RAYS.iter().filter(|_| obstacle.lighted) {
            for side in [-1.0_f32, 1.0] {
                let [from, to] = ends.map(|[x, y]| place([side * x, y - up]));
                c.line(from, to, (width + wider) * SCALE, colour);
            }
        }
    };
    rays(c, 2.0 * EDGE, Theme::BLACK);
    c.outline(&outline, 2.0 * EDGE * SCALE, Theme::BLACK);
    rays(c, 0.0, colour);
    c.polygon(&outline, colour);
    c.polygon(&dark.map(place), Theme::BLACK);
    c.disc(place([0.0, -1.0]), 1.7 * SCALE, colour);
}
