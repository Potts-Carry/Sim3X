//! A PMTiles airspace archive with one level.

use std::collections::BTreeMap;

use super::archive::{archive, message, tile_number, tiles_from_corner, varint};

const ZOOM: u32 = 7;
const EXTENT: f64 = 4_096.0;
const BUFFER: f64 = 64.0;

/// A rectangle of airspace, south, west, north and east, and what its tiles say of it.
pub(crate) struct Shelf {
    pub(crate) corners: [f64; 4],
    pub(crate) words: Vec<(&'static str, &'static str)>,
    pub(crate) numbers: Vec<(&'static str, i32)>,
}

/// The tile's part of a shelf, clipped with a margin as the real tiles are.
fn feature(
    shelf: &Shelf,
    x: u32,
    y: u32,
    keys: &mut Vec<String>,
    values: &mut Vec<Vec<u8>>,
) -> Vec<u8> {
    let [south, west, north, east] = shelf.corners;
    let on_tile = |[u, v]: [f64; 2]| {
        [(u, x), (v, y)].map(|(tiles, tile)| {
            let units = (tiles - f64::from(tile)) * EXTENT;
            units.round().clamp(-BUFFER, EXTENT + BUFFER) as i64
        })
    };
    let [left, top] = on_tile(tiles_from_corner(ZOOM, north, west));
    let [right, bottom] = on_tile(tiles_from_corner(ZOOM, south, east));
    let mut geometry = Vec::new();
    let mut pen = [0, 0];
    let ring = [[left, top], [right, top], [right, bottom], [left, bottom]];
    for (at, corner) in ring.into_iter().enumerate() {
        // One move, three lines, then close.
        match at {
            0 => varint(&mut geometry, 1 << 3 | 1),
            1 => varint(&mut geometry, 3 << 3 | 2),
            _ => {}
        }
        for axis in 0..2 {
            let step = corner[axis] - pen[axis];
            varint(&mut geometry, ((step << 1) ^ (step >> 63)) as u64);
        }
        pen = corner;
    }
    varint(&mut geometry, 1 << 3 | 7);

    let mut tags = Vec::new();
    let words = shelf.words.iter().map(|(key, word)| {
        let mut value = Vec::new();
        message(&mut value, 1, word.as_bytes());
        (*key, value)
    });
    let numbers = shelf.numbers.iter().map(|(key, number)| {
        let mut value = vec![4 << 3];
        varint(&mut value, *number as u64);
        (*key, value)
    });
    for (key, value) in words.chain(numbers) {
        varint(&mut tags, keys.len() as u64);
        varint(&mut tags, values.len() as u64);
        keys.push(key.to_owned());
        values.push(value);
    }
    let mut feature = Vec::new();
    message(&mut feature, 2, &tags);
    feature.extend([3 << 3, 3]);
    message(&mut feature, 4, &geometry);
    feature
}

fn tile(shelves: &[&Shelf], x: u32, y: u32) -> Vec<u8> {
    let (mut keys, mut values) = (Vec::new(), Vec::new());
    let features: Vec<Vec<u8>> = shelves
        .iter()
        .map(|shelf| feature(shelf, x, y, &mut keys, &mut values))
        .collect();
    let mut layer = Vec::new();
    message(&mut layer, 1, b"airspace");
    features
        .iter()
        .for_each(|body| message(&mut layer, 2, body));
    keys.iter()
        .for_each(|key| message(&mut layer, 3, key.as_bytes()));
    values
        .iter()
        .for_each(|value| message(&mut layer, 4, value));
    layer.push(5 << 3);
    varint(&mut layer, EXTENT as u64);
    layer.extend([15 << 3, 2]);
    let mut tile = Vec::new();
    message(&mut tile, 3, &layer);
    tile
}

/// An archive of `shelves`, each cut into the tiles it touches, their directory one level
/// below the root as in an archive of thousands of tiles.
pub(crate) fn airspace_archive(shelves: &[Shelf]) -> Vec<u8> {
    let mut touched: BTreeMap<u64, (u32, u32, Vec<&Shelf>)> = BTreeMap::new();
    for shelf in shelves {
        let [south, west, north, east] = shelf.corners;
        let [left, top] = tiles_from_corner(ZOOM, north, west);
        let [right, bottom] = tiles_from_corner(ZOOM, south, east);
        for x in left as u32..=right as u32 {
            for y in top as u32..=bottom as u32 {
                let tile = touched
                    .entry(tile_number(ZOOM, x, y))
                    .or_insert((x, y, Vec::new()));
                tile.2.push(shelf);
            }
        }
    }
    let tiles = touched
        .into_iter()
        .map(|(number, (x, y, shelves))| (number, tile(&shelves, x, y)))
        .collect();
    archive(ZOOM, "Test airspace (2026-10-29 / AIRAC 2611)", &tiles)
}
