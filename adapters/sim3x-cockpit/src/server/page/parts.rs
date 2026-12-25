//! A picture for a page: only the parts that have changed, each a PNG, packed side by side.
//!
//! The page engine of the simulator draws pictures of this kind; pixels that its script puts on
//! a canvas it takes without a word, and shows nothing. It needs one of its frames to unpack any
//! of them, however small, and then time for every pixel that is drawn.

use std::io::Error;

use image::codecs::png::{CompressionType, FilterType, PngEncoder};
use image::{ExtendedColorType, ImageEncoder as _};

/// The sides of a part, pixels; those at the right and lower edge may be smaller.
const PART: [usize; 2] = [256, 192];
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
    fn rows(self, rgba: &[u8], across: usize) -> impl Iterator<Item = &[u8]> {
        rgba.chunks_exact(across.max(1) * 4)
            .skip(self.top)
            .take(self.height)
            .filter_map(move |row| row.get(self.left * 4..(self.left + self.width) * 4))
    }

    /// Its message: the place of its upper left corner, and the PNG.
    fn message(self, rgba: &[u8], across: usize) -> std::io::Result<Vec<u8>> {
        let mut rgb = Vec::with_capacity(self.width * self.height * 3);
        for row in self.rows(rgba, across) {
            for [red, green, blue, _] in row.as_chunks::<4>().0 {
                rgb.extend([red, green, blue]);
            }
        }
        let mut message = Vec::with_capacity(rgb.len() / 2);
        message.extend((self.left as u16).to_le_bytes());
        message.extend((self.top as u16).to_le_bytes());
        // It goes no further than this computer, so time counts and size does not.
        PngEncoder::new_with_quality(&mut message, CompressionType::Fast, FilterType::Up)
            .write_image(
                &rgb,
                self.width as u32,
                self.height as u32,
                ExtendedColorType::Rgb8,
            )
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

/// The messages for what is different in `rgba` from `before`, both pictures of `size`. All of
/// it is when there is no picture before.
pub(super) fn changed(size: [u32; 2], before: &[u8], rgba: &[u8]) -> std::io::Result<Vec<Vec<u8>>> {
    let across = size[0] as usize;
    let first = before.len() != rgba.len();
    let changed: Vec<Place> = places(size)
        .filter(|place| first || !place.rows(before, across).eq(place.rows(rgba, across)))
        .collect();
    let share = changed.len().div_ceil(PACKERS).max(1);
    let pack = |places: &[Place]| -> std::io::Result<Vec<Vec<u8>>> {
        places
            .iter()
            .map(|place| place.message(rgba, across))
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
