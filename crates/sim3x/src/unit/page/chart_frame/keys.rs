//! The keys in the upper right of a map: its range, and the way back to the aircraft.

use sim_glass::{Canvas, Point, Rect, Rgba8, Theme, Ui, pt};

use super::super::super::act::Act;
use super::super::super::symbols;

/// Width and height of a key's cell.
const CELL: [f32; 2] = [44.0, 44.0];
/// Radius of a round key.
const KEY_PX: f32 = 17.0;

/// What a key does to the map.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Key {
    Out,
    In,
    Back,
}

/// The two keys that change the range.
pub(crate) fn zoom_buttons(ui: &mut Ui<'_, '_, Act>, rect: Rect, acts: [Act; 2]) {
    strip(ui, rect, Some(acts), None);
}

/// The keys in their frame: the two of `zooms`, in and out, and the one that goes `back` to
/// the aircraft.
pub(super) fn strip(
    ui: &mut Ui<'_, '_, Act>,
    rect: Rect,
    zooms: Option<[Act; 2]>,
    back: Option<Act>,
) {
    // Zooming in is below zooming out.
    let zooms = zooms
        .into_iter()
        .flat_map(|[closer, wider]| [(Key::Out, wider), (Key::In, closer)]);
    let keys: Vec<(Key, Act)> = zooms.chain(back.map(|act| (Key::Back, act))).collect();
    if keys.is_empty() {
        return;
    }
    let [w, h] = CELL;
    let frame = Rect::new(
        rect.right() - w - 4.0,
        rect.y + 4.0,
        w,
        h * keys.len() as f32,
    );
    ui.canvas
        .shade(frame, Rgba8::rgb(58, 62, 66), Rgba8::rgb(24, 26, 28));
    for (index, (key, act)) in (0_u8..).zip(keys) {
        let cell = Rect::new(frame.x, frame.y + f32::from(index) * h, w, h);
        draw(ui.canvas, cell.centre(), key);
        ui.hit(cell, act);
    }
    ui.canvas.frame(frame, 2.0, Theme::CYAN);
}

fn draw(c: &mut Canvas<'_>, at: Point, key: Key) {
    if key == Key::Back {
        back(c, at);
        return;
    }
    c.disc(at, KEY_PX, Rgba8::rgb(74, 78, 82));
    c.disc(at, KEY_PX - 1.5, Rgba8::rgb(138, 142, 146));
    let mut bars = vec![[20.0, 5.0]];
    if key == Key::In {
        bars.push([5.0, 20.0]);
    }
    // The edge of both bars lies beneath the white of either.
    for (wider, colour) in [(2.6, Theme::BLACK), (0.0, Theme::WHITE)] {
        for [w, h] in &bars {
            c.fill(Rect::centred(at, w + wider, h + wider), colour);
        }
    }
}

/// The aircraft with an arrow that turns back to it.
fn back(c: &mut Canvas<'_>, at: Point) {
    symbols::ownship(c, pt(at.x, at.y - 4.0), 0.0, 12.0);
    let (left, right, y) = (at.x - 8.0, at.x + 11.0, at.y + 14.0);
    let way = [
        pt(right, y - 9.0),
        pt(right, y - 3.0),
        pt(right - 3.0, y),
        pt(left, y),
    ];
    let head = [
        pt(left - 5.0, y),
        pt(left + 2.0, y - 4.5),
        pt(left + 2.0, y + 4.5),
    ];
    c.path(&way, 2.0, Theme::WHITE);
    c.polygon(&head, Theme::WHITE);
}
