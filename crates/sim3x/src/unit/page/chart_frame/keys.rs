//! The keys in the upper right of a map: its range, and the way back to the aircraft.

use sim_glass::{Canvas, Point, Rect, Rgba8, Theme, Ui, pt};

use sim3x_avionics::Suite;

use super::super::super::act::Act;
use super::super::super::symbols;

/// From the middle of one key to that of the next.
const PITCH: f32 = 60.0;
/// How far the first key's place is from the map's corner, and its width and height.
const FIRST: [f32; 4] = [2.0, 4.5, 58.0, 57.0];
/// What stays free between the keys of the range and the one that goes back.
const APART: f32 = 28.0;
/// A key's place lets the map be seen, less so toward its foot.
const GROUND: [Rgba8; 2] = [Rgba8::rgba(60, 66, 70, 128), Rgba8::rgba(0, 0, 0, 128)];
/// The room they take at the left of a small map.
pub(crate) const INSET_KEYS_W: f32 = 60.0;
/// Radius of a round key.
const KEY_PX: f32 = 22.0;

/// What a key does to the map.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Key {
    Out,
    In,
    Back,
}

/// Frames the keys that lie in `keys`: the ring of a knob does the same as they do.
pub(crate) fn frame(c: &mut Canvas<'_>, keys: Rect) {
    let around = Rect::new(keys.x + 2.0, keys.y + 0.5, keys.w - 2.0, keys.h);
    c.frame(around, Theme::FOCUS_PX, Theme::FOCUS);
}

/// The two keys that change the range of the small map in `rect`: one above the other in its
/// lower left, where they leave the most of the ground ahead free.
pub(crate) fn inset_keys(ui: &mut Ui<'_, '_, Act>, rect: Rect, [closer, wider]: [Act; 2]) {
    let [_, _, w, h] = FIRST;
    for (row, (key, act)) in [(Key::In, closer), (Key::Out, wider)]
        .into_iter()
        .enumerate()
    {
        let foot = rect.bottom() - 2.0 - PITCH * row as f32;
        put(ui, Rect::new(rect.x, foot - h, w, h), key, act);
    }
}

/// The two keys that change the range, unless the pilot has them hidden.
pub(crate) fn zoom_buttons(ui: &mut Ui<'_, '_, Act>, suite: &Suite, rect: Rect, acts: [Act; 2]) {
    strip(ui, suite, rect, acts, None);
}

/// The keys: the two of `zooms`, in and out, unless the pilot has them hidden, and the one
/// that goes `back` to the aircraft.
pub(super) fn strip(
    ui: &mut Ui<'_, '_, Act>,
    suite: &Suite,
    rect: Rect,
    zooms: [Act; 2],
    back: Option<Act>,
) {
    let zooms = suite.settings.display.zoom_buttons.then_some(zooms);
    // Zooming in is below zooming out.
    let zooms = zooms
        .into_iter()
        .flat_map(|[closer, wider]| [(Key::Out, wider), (Key::In, closer)]);
    let [right, down, w, h] = FIRST;
    let left = rect.right() - right - w;
    for (index, (key, act)) in (0_u8..).zip(zooms.chain(back.map(|act| (Key::Back, act)))) {
        let row = rect.y + down + f32::from(index) * PITCH;
        let y = if key == Key::Back && index > 0 {
            row + APART
        } else {
            row
        };
        put(ui, Rect::new(left, y, w, h), key, act);
    }
}

fn put(ui: &mut Ui<'_, '_, Act>, cell: Rect, key: Key, act: Act) {
    let [top, bottom] = GROUND;
    ui.canvas.shade(cell, top, bottom);
    ui.canvas
        .frame(cell, 1.2, Theme::with_alpha(Theme::EDGE, 130));
    draw(ui.canvas, cell.centre(), key);
    ui.hit(cell, act);
}

fn draw(c: &mut Canvas<'_>, at: Point, key: Key) {
    if key == Key::Back {
        back(c, at);
        return;
    }
    c.disc(at, KEY_PX, Rgba8::rgb(40, 40, 40));
    // Lit from the front: brighter toward its middle.
    for step in 1..=6_u8 {
        let part = f32::from(step) / 6.0;
        let grey = Theme::mix(
            Rgba8::rgb(84, 84, 84),
            Rgba8::rgb(200, 200, 200),
            part.sqrt(),
        );
        c.disc(at, KEY_PX - 1.0 - 9.0 * part, grey);
    }
    let mut bars = vec![[23.0, 6.0]];
    if key == Key::In {
        bars.push([6.0, 23.0]);
    }
    // The edge of both bars lies beneath the white of either.
    for (wider, colour) in [(2.0, Theme::BLACK), (0.0, Theme::WHITE)] {
        for [w, h] in &bars {
            c.fill(Rect::centred(at, w + wider, h + wider), colour);
        }
    }
}

/// The aircraft with an arrow that turns back to it.
fn back(c: &mut Canvas<'_>, at: Point) {
    symbols::ownship(c, pt(at.x, at.y - 2.0), 0.0, 21.0);
    let place = |x: f32, y: f32| pt(at.x + x, at.y + y);
    let way = [
        place(9.0, 23.5),
        place(18.0, 22.5),
        place(23.0, 19.5),
        place(22.5, 16.0),
        place(17.0, 14.0),
        place(9.0, 14.0),
    ];
    let head = [place(2.0, 14.0), place(10.0, 9.5), place(10.0, 18.5)];
    c.path(&way, 5.0, Theme::BLACK);
    c.edged_polygon(&head, Theme::WHITE, 1.2, Theme::BLACK);
    c.path(&way, 2.6, Theme::WHITE);
}
