//! An archive of airport surfaces with one level.

use std::collections::{BTreeMap, BTreeSet};

use super::archive::{archive, message, tile_number, tiles_from_corner, varint};

const ZOOM: u32 = 13;
const EXTENT: f64 = 8_192.0;
/// How far a tile reaches over its edges, in its own units.
const BUFFER: f64 = 160.0;

/// A thing on the ground: its layer and words, and its points as latitude and longitude.
pub(crate) struct Mark {
    pub(crate) layer: &'static str,
    pub(crate) words: Vec<(&'static str, &'static str)>,
    /// 1 for places, 2 for lines and 3 for the corners of an area.
    pub(crate) shape: u64,
    pub(crate) points: Vec<[f64; 2]>,
}

/// A mark with its points on one tile.
type Drawn<'a> = (&'a Mark, Vec<[i64; 2]>);

/// The mark's points on a tile, clipped with a margin as the real tiles are, when any of it
/// lies there. Only shapes with sides along the tile's stay true when they are cut.
fn on_tile(mark: &Mark, x: u32, y: u32) -> Option<Vec<[i64; 2]>> {
    let units = mark.points.iter().map(|[lat, lon]| {
        let [u, v] = tiles_from_corner(ZOOM, *lat, *lon);
        [(u, x), (v, y)].map(|(tiles, tile)| (tiles - f64::from(tile)) * EXTENT)
    });
    let units: Vec<[f64; 2]> = units.collect();
    let range = |axis: usize| {
        let along = units.iter().map(move |at| at[axis]);
        [
            along.clone().fold(f64::INFINITY, f64::min),
            along.fold(f64::NEG_INFINITY, f64::max),
        ]
    };
    let meets = |[low, high]: [f64; 2]| high >= -BUFFER && low <= EXTENT + BUFFER;
    let clipped = |unit: f64| unit.round().clamp(-BUFFER, EXTENT + BUFFER) as i64;
    let here = meets(range(0)) && meets(range(1));
    here.then(|| units.iter().map(|at| at.map(clipped)).collect())
}

fn geometry(shape: u64, points: &[[i64; 2]]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut pen = [0, 0];
    for (index, at) in points.iter().enumerate() {
        match index {
            0 => varint(&mut out, 1 << 3 | 1),
            1 => varint(&mut out, (points.len() as u64 - 1) << 3 | 2),
            _ => {}
        }
        for axis in 0..2 {
            let step = at[axis] - pen[axis];
            varint(&mut out, ((step << 1) ^ (step >> 63)) as u64);
        }
        pen = *at;
    }
    if shape == 3 {
        varint(&mut out, 1 << 3 | 7);
    }
    out
}

/// A value of a layer: a word, or a number as the real features have too.
fn value(word: Option<&str>) -> Vec<u8> {
    let mut value = Vec::new();
    match word {
        Some(word) => message(&mut value, 1, word.as_bytes()),
        None => value.extend([4 << 3, 1]),
    }
    value
}

fn layer(name: &str, marks: &[Drawn<'_>]) -> Vec<u8> {
    let (mut keys, mut values) = (vec!["chart_only"], vec![value(None)]);
    let mut layer = Vec::new();
    message(&mut layer, 1, name.as_bytes());
    for (mark, points) in marks {
        let mut tags = vec![0, 0];
        for (key, word) in &mark.words {
            varint(&mut tags, keys.len() as u64);
            varint(&mut tags, values.len() as u64);
            keys.push(*key);
            values.push(value(Some(word)));
        }
        let mut feature = Vec::new();
        message(&mut feature, 2, &tags);
        varint(&mut feature, 3 << 3);
        varint(&mut feature, mark.shape);
        message(&mut feature, 4, &geometry(mark.shape, points));
        message(&mut layer, 2, &feature);
    }
    let keys = keys.iter().map(|key| key.as_bytes());
    keys.for_each(|key| message(&mut layer, 3, key));
    values.iter().for_each(|v| message(&mut layer, 4, v));
    varint(&mut layer, 5 << 3);
    varint(&mut layer, EXTENT as u64);
    layer
}

/// An archive of `marks`, each cut into the tiles it touches.
pub(crate) fn surface_archive(marks: &[Mark]) -> Vec<u8> {
    let corners = marks.iter().flat_map(|mark| &mark.points);
    let mut touched = BTreeSet::new();
    for [lat, lon] in corners {
        let [u, v] = tiles_from_corner(ZOOM, *lat, *lon).map(|tiles| tiles as u32);
        // The neighbours too, whose margins reach over the edge.
        for x in u - 1..=u + 1 {
            touched.extend((v - 1..=v + 1).map(|y| (x, y)));
        }
    }
    let mut tiles = BTreeMap::new();
    for (x, y) in touched {
        let mut layers: BTreeMap<&str, Vec<Drawn<'_>>> = BTreeMap::new();
        for mark in marks {
            if let Some(points) = on_tile(mark, x, y) {
                layers.entry(mark.layer).or_default().push((mark, points));
            }
        }
        if !layers.is_empty() {
            let mut tile = Vec::new();
            for (name, marks) in &layers {
                message(&mut tile, 3, &layer(name, marks));
            }
            tiles.insert(tile_number(ZOOM, x, y), tile);
        }
    }
    archive(ZOOM, "Test surfaces AIRAC 2612 (2026-11-26)", &tiles)
}
