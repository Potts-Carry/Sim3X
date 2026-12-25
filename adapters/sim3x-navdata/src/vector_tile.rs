//! Reads the features of a vector tile: a protocol buffer of layers, each with a list of
//! keys and one of values that its features point into.

use std::collections::BTreeMap;

use crate::archive::Damage;

/// What a field of a protocol buffer holds.
#[derive(Debug, Clone, Copy)]
enum Field<'a> {
    Number(u64),
    Bytes(&'a [u8]),
}

/// What the points of a feature are.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Shape {
    /// Places.
    Points,
    /// Lines.
    Lines,
    /// Closed outlines, those of the holes wound the other way.
    Areas,
}

/// A feature whose geometry has not been read yet.
pub(crate) struct Feature<'a> {
    /// Its words by their keys. Numbers are left out.
    pub(crate) words: BTreeMap<&'a str, &'a str>,
    pub(crate) shape: Shape,
    geometry: &'a [u8],
    extent: f64,
}

/// A layer of a tile.
pub(crate) struct Layer<'a> {
    pub(crate) name: &'a str,
    extent: f64,
    keys: Vec<&'a str>,
    /// Those that are not words are none.
    values: Vec<Option<&'a str>>,
    features: Vec<&'a [u8]>,
}

fn cut_short(what: &str) -> Damage {
    format!("a {what} of a tile is cut short")
}

/// Reads a number of seven bits to the byte, the lowest first.
fn number(rest: &mut &[u8]) -> Option<u64> {
    let mut value = 0_u64;
    for shift in (0..64).step_by(7) {
        let (byte, after) = rest.split_first()?;
        *rest = after;
        value |= u64::from(byte & 0x7f) << shift;
        if byte & 0x80 == 0 {
            return Some(value);
        }
    }
    None
}

fn numbers(mut bytes: &[u8]) -> Option<Vec<u64>> {
    let mut numbers = Vec::with_capacity(bytes.len());
    while !bytes.is_empty() {
        numbers.push(number(&mut bytes)?);
    }
    Some(numbers)
}

/// The fields of a message with their numbers. Fixed-width ones are left out.
fn fields(mut rest: &[u8]) -> Option<Vec<(u64, Field<'_>)>> {
    let mut fields = Vec::new();
    while !rest.is_empty() {
        let key = number(&mut rest)?;
        let length = match key & 7 {
            0 => {
                fields.push((key >> 3, Field::Number(number(&mut rest)?)));
                continue;
            }
            1 => 8,
            2 => usize::try_from(number(&mut rest)?).ok()?,
            5 => 4,
            _ => return None,
        };
        let (bytes, after) = rest.split_at_checked(length)?;
        rest = after;
        if key & 7 == 2 {
            fields.push((key >> 3, Field::Bytes(bytes)));
        }
    }
    Some(fields)
}

fn text(bytes: &[u8]) -> &str {
    std::str::from_utf8(bytes).unwrap_or_default()
}

/// The layers of an unpacked tile.
pub(crate) fn layers(tile: &[u8]) -> Result<Vec<Layer<'_>>, Damage> {
    let whole = fields(tile).ok_or_else(|| cut_short("layer"))?;
    let mut layers = Vec::new();
    for (key, field) in whole {
        if let (3, Field::Bytes(bytes)) = (key, field) {
            layers.push(Layer::read(bytes).ok_or_else(|| cut_short("layer"))?);
        }
    }
    Ok(layers)
}

impl<'a> Layer<'a> {
    fn read(bytes: &'a [u8]) -> Option<Self> {
        let mut layer = Self {
            name: "",
            extent: 4_096.0,
            keys: Vec::new(),
            values: Vec::new(),
            features: Vec::new(),
        };
        for field in fields(bytes)? {
            match field {
                (1, Field::Bytes(name)) => layer.name = text(name),
                (2, Field::Bytes(feature)) => layer.features.push(feature),
                (3, Field::Bytes(key)) => layer.keys.push(text(key)),
                (4, Field::Bytes(value)) => {
                    let word = fields(value)?.into_iter().find_map(|field| match field {
                        (1, Field::Bytes(word)) => Some(text(word)),
                        _ => None,
                    });
                    layer.values.push(word);
                }
                (5, Field::Number(extent)) if extent > 0 => layer.extent = extent as f64,
                _ => {}
            }
        }
        Some(layer)
    }

    /// Its features, those without a shape left out.
    pub(crate) fn features(&self) -> Result<Vec<Feature<'a>>, Damage> {
        let mut features = Vec::with_capacity(self.features.len());
        for bytes in &self.features {
            features.extend(self.feature(bytes).ok_or_else(|| cut_short("feature"))?);
        }
        Ok(features)
    }

    fn feature(&self, bytes: &'a [u8]) -> Option<Option<Feature<'a>>> {
        let (mut words, mut shape, mut geometry) = (BTreeMap::new(), None, &[][..]);
        for field in fields(bytes)? {
            match field {
                (2, Field::Bytes(tags)) => {
                    let tags = numbers(tags)?;
                    let place = |at: &u64| usize::try_from(*at).ok();
                    for [key, value] in tags.as_chunks::<2>().0 {
                        let key = self.keys.get(place(key)?)?;
                        if let Some(word) = self.values.get(place(value)?)? {
                            words.insert(*key, *word);
                        }
                    }
                }
                (3, Field::Number(kind)) => {
                    shape = match kind {
                        1 => Some(Shape::Points),
                        2 => Some(Shape::Lines),
                        3 => Some(Shape::Areas),
                        _ => None,
                    }
                }
                (4, Field::Bytes(commands)) => geometry = commands,
                _ => {}
            }
        }
        Some(shape.map(|shape| Feature {
            words,
            shape,
            geometry,
            extent: self.extent,
        }))
    }
}

impl Feature<'_> {
    /// Its points, lines or outlines, in parts of the tile's side from its north-west
    /// corner. They may run a little past the tile, so that neighbours overlap.
    pub(crate) fn parts(&self) -> Result<Vec<Vec<[f64; 2]>>, Damage> {
        parts(self.geometry, self.extent).ok_or_else(|| cut_short("shape"))
    }
}

/// Follows a pen: a command says how many moves or lines follow, and each is a step from
/// the place before.
fn parts(geometry: &[u8], extent: f64) -> Option<Vec<Vec<[f64; 2]>>> {
    const MOVE: u64 = 1;
    const LINE: u64 = 2;
    let step = |zigzag: u64| (zigzag >> 1) as i64 ^ -((zigzag & 1) as i64);
    let mut rest = geometry;
    let (mut pen, mut parts) = ([0_i64; 2], Vec::<Vec<[f64; 2]>>::new());
    while !rest.is_empty() {
        let command = number(&mut rest)?;
        if !matches!(command & 7, MOVE | LINE) {
            continue;
        }
        for _ in 0..command >> 3 {
            for axis in &mut pen {
                *axis = axis.checked_add(step(number(&mut rest)?))?;
            }
            let at = pen.map(|axis| axis as f64 / extent);
            if command & 7 == MOVE {
                parts.push(vec![at]);
            } else {
                parts.last_mut()?.push(at);
            }
        }
    }
    Some(parts)
}
