use super::*;

const SIZE: [u32; 2] = [300, 200];

/// Every pixel is another.
fn picture() -> Vec<u8> {
    let pixel = |at: u32| [at as u8, (at >> 8) as u8, (at >> 16) as u8, 255];
    (0..SIZE[0] * SIZE[1]).flat_map(pixel).collect()
}

/// Draws the messages over `onto`, as the page does.
fn draw(messages: &[Vec<u8>], onto: &mut [u8]) {
    for message in messages {
        let [left, top] = [&message[..2], &message[2..4]]
            .map(|side| usize::from(u16::from_le_bytes([side[0], side[1]])));
        let format = image::ImageFormat::Png;
        let part = image::load_from_memory_with_format(&message[4..], format).unwrap();
        for (x, y, pixel) in part.into_rgba8().enumerate_pixels() {
            let at = ((top + y as usize) * SIZE[0] as usize + left + x as usize) * 4;
            onto[at..at + 4].copy_from_slice(&pixel.0);
        }
    }
}

#[test]
fn the_parts_make_the_whole_picture() {
    let rgba = picture();
    let messages = changed(SIZE, &[], &rgba).unwrap();
    assert_eq!(messages.len(), 4);
    let mut canvas = vec![0; rgba.len()];
    draw(&messages, &mut canvas);
    assert_eq!(canvas, rgba);
}

#[test]
fn only_what_has_changed_is_sent() {
    let before = picture();
    let mut after = before.clone();
    // The last pixel of all, in the smallest part.
    let last = after.len() - 4;
    after[last] ^= 1;
    let messages = changed(SIZE, &before, &after).unwrap();
    assert_eq!(messages.len(), 1);
    assert_eq!(messages[0][..4], [0, 1, 192, 0]);
    let mut canvas = before.clone();
    draw(&messages, &mut canvas);
    assert_eq!(canvas, after);
    assert!(changed(SIZE, &after, &after).unwrap().is_empty());
}
