//! A picture for a page: only what has changed, in a few parts, each a PNG, packed side by side.
//!
//! The page engine of the simulator draws pictures of this kind; pixels that its script puts on
//! a canvas it takes without a word, and shows nothing. For each part it makes several things
//! anew, which it clears away in stops that are felt in the simulator, and it takes time for
//! every byte and every pixel. So the parts are few, and as small as what has changed in them.
//!
//! In a part that does not come whole a pixel without colour says "as before". Every other is
//! opaque, as the panel is. Such a part is right only over the picture before.

use std::io::Error;

use image::codecs::png::{CompressionType, FilterType, PngEncoder};
use image::{ExtendedColorType, ImageEncoder as _};

/// The most that a part spans, pixels.
const PART: [usize; 2] = [512, 384];
/// So many threads pack at once.
const PACKERS: usize = 4;

/// Where a part is in the picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Place {
    left: usize,
    top: usize,
    width: usize,
    height: usize,
}

impl Place {
    /// Its rows of the picture `rgba`, which is `across` pixels wide.
    fn rows(self, rgba: &[u8], across: usize) -> impl Iterator<Item = &[[u8; 4]]> {
        rgba.chunks_exact(across.max(1) * 4)
            .skip(self.top)
            .take(self.height)
            .filter_map(move |row| {
                let row = row.as_chunks::<4>().0;
                row.get(self.left..self.left + self.width)
            })
    }

    /// The smallest place in it with all that is different in `rgba` from `before`.
    fn changed(self, before: &[u8], rgba: &[u8], across: usize) -> Option<Self> {
        let rows = self.rows(before, across).zip(self.rows(rgba, across));
        let mut edges: Option<[usize; 4]> = None;
        for (row, (old, new)) in rows.enumerate().filter(|(_, (old, new))| old != new) {
            let differs = || old.iter().zip(new).map(|(old, new)| old != new);
            let first = differs().position(|is| is).unwrap_or(0);
            let last = differs().rposition(|is| is).unwrap_or(first);
            let [left, top, right, _] = edges.unwrap_or([first, row, last, row]);
            edges = Some([left.min(first), top, right.max(last), row]);
        }
        edges.map(|[left, top, right, bottom]| Self {
            left: self.left + left,
            top: self.top + top,
            width: right - left + 1,
            height: bottom - top + 1,
        })
    }

    /// Its message: the place of its upper left corner, and the PNG, in which what is as in
    /// `before` has no colour. Without one all of it has its colour.
    fn message(
        self,
        before: Option<&[u8]>,
        rgba: &[u8],
        across: usize,
    ) -> std::io::Result<Vec<u8>> {
        let pixels = self.width * self.height;
        let mut colours = Vec::with_capacity(pixels * 4);
        let kind = if let Some(before) = before {
            let rows = self.rows(before, across).zip(self.rows(rgba, across));
            for (old, new) in rows.flat_map(|(old, new)| old.iter().zip(new)) {
                let [red, green, blue, _] = *new;
                let sent = [red, green, blue, u8::MAX];
                colours.extend(if old == new { [0; 4] } else { sent });
            }
            ExtendedColorType::Rgba8
        } else {
            for [red, green, blue, _] in self.rows(rgba, across).flatten() {
                colours.extend([red, green, blue]);
            }
            ExtendedColorType::Rgb8
        };
        let mut message = Vec::with_capacity(pixels);
        message.extend((self.left as u16).to_le_bytes());
        message.extend((self.top as u16).to_le_bytes());
        // It goes no further than this computer, so time counts more than size.
        PngEncoder::new_with_quality(&mut message, CompressionType::Fast, FilterType::Up)
            .write_image(&colours, self.width as u32, self.height as u32, kind)
            .map_err(Error::other)?;
        Ok(message)
    }
}

/// The parts of a picture of `size`.
fn places([width, height]: [u32; 2]) -> impl Iterator<Item = Place> {
    let [width, height] = [width as usize, height as usize];
    let [across, down] = PART;
    (0..height).step_by(down).flat_map(move |top| {
        (0..width).step_by(across).map(move |left| Place {
            left,
            top,
            width: across.min(width - left),
            height: down.min(height - top),
        })
    })
}

/// The messages for what is different in `rgba` from `before`, both pictures of `size`, or for
/// all of it when there is no picture before. If they are to be `opaque`, what lies between
/// the pixels that have changed is sent again.
pub(super) fn changed(
    size: [u32; 2],
    before: &[u8],
    rgba: &[u8],
    opaque: bool,
) -> std::io::Result<Vec<Vec<u8>>> {
    let across = size[0] as usize;
    let before = (before.len() == rgba.len()).then_some(before);
    let changed: Vec<Place> = places(size)
        .filter_map(|place| match before {
            Some(before) => place.changed(before, rgba, across),
            None => Some(place),
        })
        .collect();
    let under = before.filter(|_| !opaque);
    let share = changed.len().div_ceil(PACKERS).max(1);
    let pack = |places: &[Place]| -> std::io::Result<Vec<Vec<u8>>> {
        places
            .iter()
            .map(|place| place.message(under, rgba, across))
            .collect()
    };
    std::thread::scope(|scope| {
        let packing: Vec<_> = changed
            .chunks(share)
            .map(|places| scope.spawn(move || pack(places)))
            .collect();
        let mut messages = Vec::with_capacity(changed.len());
        for packed in packing {
            let packed = packed
                .join()
                .map_err(|_| Error::other("a part could not be packed"))?;
            messages.extend(packed?);
        }
        Ok(messages)
    })
}

#[cfg(test)]
mod tests;
