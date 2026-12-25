//! PMTiles archives of vector tiles with one level.

use std::collections::BTreeMap;
use std::io::Write;

use flate2::{Compression, write::GzEncoder};

pub(crate) fn varint(out: &mut Vec<u8>, mut value: u64) {
    while value >= 0x80 {
        out.push(value as u8 | 0x80);
        value >>= 7;
    }
    out.push(value as u8);
}

/// A length-delimited field of a protocol buffer.
pub(crate) fn message(out: &mut Vec<u8>, field: u64, body: &[u8]) {
    varint(out, field << 3 | 2);
    varint(out, body.len() as u64);
    out.extend(body);
}

fn gzip(bytes: &[u8]) -> Vec<u8> {
    let mut packer = GzEncoder::new(Vec::new(), Compression::fast());
    packer.write_all(bytes).unwrap();
    packer.finish().unwrap()
}

/// A place in tiles from the north-west corner of the level.
pub(crate) fn tiles_from_corner(zoom: u32, lat: f64, lon: f64) -> [f64; 2] {
    let side = f64::from(1_u32 << zoom);
    let y = (1.0 - lat.to_radians().tan().asinh() / std::f64::consts::PI) / 2.0;
    [(lon + 180.0) / 360.0 * side, y * side]
}

/// The number of a tile along the archive's curve through all levels.
pub(crate) fn tile_number(zoom: u32, mut x: u32, mut y: u32) -> u64 {
    let mut number = ((1_u64 << (2 * zoom)) - 1) / 3;
    let mut side = 1_u32 << (zoom - 1);
    while side > 0 {
        let (across, down) = (u32::from(x & side != 0), u32::from(y & side != 0));
        number += u64::from(side) * u64::from(side) * u64::from((3 * across) ^ down);
        if down == 0 {
            if across == 1 {
                x = (side - 1).wrapping_sub(x) & (side - 1);
                y = (side - 1).wrapping_sub(y) & (side - 1);
            }
            std::mem::swap(&mut x, &mut y);
        }
        x &= side - 1;
        y &= side - 1;
        side >>= 1;
    }
    number
}

fn directory(entries: &[(u64, u64, usize, usize)]) -> Vec<u8> {
    let mut out = Vec::new();
    varint(&mut out, entries.len() as u64);
    let mut last = 0;
    for (tile, ..) in entries {
        varint(&mut out, tile - last);
        last = *tile;
    }
    entries.iter().for_each(|entry| varint(&mut out, entry.1));
    entries
        .iter()
        .for_each(|entry| varint(&mut out, entry.2 as u64));
    entries
        .iter()
        .for_each(|entry| varint(&mut out, entry.3 as u64 + 1));
    out
}

/// An archive called `name` of `tiles` by their numbers, all on the level `zoom`.
pub(crate) fn archive(zoom: u32, name: &str, tiles: &BTreeMap<u64, Vec<u8>>) -> Vec<u8> {
    described(zoom, &format!(r#"{{"name":"{name}"}}"#), tiles)
}

/// An archive with `metadata`, a text of JSON. The directory of its tiles is one level below
/// the root as in an archive of thousands of tiles.
pub(crate) fn described(zoom: u32, metadata: &str, tiles: &BTreeMap<u64, Vec<u8>>) -> Vec<u8> {
    let (mut data, mut entries) = (Vec::new(), Vec::new());
    for (number, tile) in tiles {
        let packed = gzip(tile);
        entries.push((*number, 1, packed.len(), data.len()));
        data.extend(packed);
    }
    let leaf = gzip(&directory(&entries));
    let root = gzip(&directory(&[(entries[0].0, 0, leaf.len(), 0)]));
    let metadata = gzip(metadata.as_bytes());
    let mut archive = b"PMTiles\x03".to_vec();
    let mut offset = 127;
    for part in [&root, &metadata, &leaf, &data] {
        archive.extend((offset as u64).to_le_bytes());
        archive.extend((part.len() as u64).to_le_bytes());
        offset += part.len();
    }
    archive.extend([entries.len() as u64; 3].map(u64::to_le_bytes).concat());
    // Clustered, gzip inside and out, vector tiles, one level.
    archive.extend([1, 2, 2, 1, zoom as u8, zoom as u8]);
    archive.resize(127, 0);
    archive.extend([root, metadata, leaf, data].concat());
    archive
}
