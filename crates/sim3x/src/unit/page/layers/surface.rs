//! Hold lines, hot spots and taxiway letters on the ground of an airport.

use sim_glass::{Canvas, MapProjection, PageCaps, Point, Rect, Rgba8, Theme};

use sim3x_avionics::navdata::{SurfaceKind, SurfacePart};

use super::super::super::View;
use super::super::super::detail::Shows;
use super::super::super::style::bold;
use super::{Room, may_show, traced};

const HOT_SPOT: Rgba8 = Rgba8::rgb(226, 58, 214);
const HOLD_LINE: Rgba8 = Rgba8::rgb(250, 214, 30);
/// Between two plates with the letters of one taxiway, pixels.
const REPEATED_PX: f32 = 150.0;
/// The most parts drawn of a kind. The largest airports have fewer in view.
const MOST: usize = 240;

/// What a chart marks on the ground of the airports near, where the map is close enough to
/// show their taxiways. The host draws the pavement itself beneath the map.
pub(crate) fn surface(c: &mut Canvas<'_>, view: &View<'_>, map: &MapProjection, room: &mut Room) {
    if !Shows::on(view, map).diagrams() {
        return;
    }
    let parts = &view.cache.around.surface;
    let lines = |kinds: &'static [SurfaceKind]| {
        let of_kind = parts.iter().filter(|part| kinds.contains(&part.kind));
        let outlines = of_kind.flat_map(|part| &part.outlines);
        let traced = outlines.map(|outline| traced(map, outline));
        traced.filter(|line| may_show(line, map.rect)).take(MOST)
    };
    for line in lines(&[SurfaceKind::HoldLine, SurfaceKind::InstrumentHoldLine]) {
        c.path(&line, 4.6, Theme::BLACK);
        c.path(&line, 2.6, HOLD_LINE);
    }
    for mut outline in lines(&[SurfaceKind::HotSpot]) {
        outline.extend(outline.first().copied());
        c.path(&outline, 2.4, HOT_SPOT);
    }
    letters(c, map, room, parts);
}

/// The letters of the taxiways with a dark edge, where there is room, and those of one
/// taxiway only so often.
fn letters(c: &mut Canvas<'_>, map: &MapProjection, room: &mut Room, parts: &[SurfacePart]) {
    let style = bold(PageCaps::SMALL, Theme::WHITE);
    let mut placed: Vec<(&str, Point)> = Vec::new();
    let named = parts
        .iter()
        .filter(|part| part.kind == SurfaceKind::TaxiwayName);
    for part in named {
        let Some(place) = part.outlines.iter().flatten().next() else {
            continue;
        };
        let at = map.project(place.lat_deg, place.lon_deg);
        let near = |(name, other): &(&str, Point)| {
            *name == part.name && (other.x - at.x).hypot(other.y - at.y) < REPEATED_PX
        };
        if !map.rect.contains(at) || placed.iter().any(near) || placed.len() >= MOST {
            continue;
        }
        let plate = Rect::centred(at, c.width(style, &part.name) + 5.0, 14.0);
        if room.take(plate) {
            c.rimmed_text(plate.centre(), style, (1.8, Theme::BLACK), &part.name);
            placed.push((&part.name, at));
        }
    }
}
