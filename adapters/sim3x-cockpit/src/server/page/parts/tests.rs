use super::*;

const SIZE: [u32; 2] = [600, 400];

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
            match pixel.0[3] {
                0 => {}
                255 => onto[at..at + 4].copy_from_slice(&pixel.0),
                half => panic!("a pixel is mixed with the one before: {half}"),
            }
        }
    }
}

fn differences(before: &[u8], after: &[u8]) -> Vec<Vec<u8>> {
    changed(SIZE, before, after, false).unwrap()
}

#[test]
fn the_parts_make_the_whole_picture() {
    let rgba = picture();
    let messages = differences(&[], &rgba);
    assert_eq!(messages.len(), 4);
    // Whatever was there before.
    let mut canvas = vec![99; rgba.len()];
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
    let messages = differences(&before, &after);
    assert_eq!(messages.len(), 1);
    assert_eq!(messages[0][..4], [87, 2, 143, 1]);
    let mut canvas = before.clone();
    draw(&messages, &mut canvas);
    assert_eq!(canvas, after);
    assert!(differences(&after, &after).is_empty());
}

#[test]
fn what_lies_between_is_left_as_it_was_or_sent_again() {
    let before = picture();
    let mut after = before.clone();
    // Two corners of what is sent, and black, which is a colour as any other.
    for [x, y] in [[10, 20], [40, 50]] {
        let at = (y * SIZE[0] as usize + x) * 4;
        after[at..at + 3].fill(0);
    }
    for opaque in [false, true] {
        let messages = changed(SIZE, &before, &after, opaque).unwrap();
        assert_eq!(messages.len(), 1);
        let mut canvas = before.clone();
        draw(&messages, &mut canvas);
        assert_eq!(canvas, after);
        // Over anything else it shows which pixels came.
        let mut other = vec![99; before.len()];
        draw(&messages, &mut other);
        let came = other.chunks(4).filter(|pixel| **pixel != [99; 4]).count();
        assert_eq!(came, if opaque { 31 * 31 } else { 2 });
    }
}

/// The panel is opaque. If a pixel of it were not, the page would still not mix it with the
/// picture before.
#[test]
fn a_pixel_that_lets_light_through_comes_in_its_colour() {
    let before = picture();
    for alpha in [0, 1, 128, 254] {
        let mut after = before.clone();
        after[4..8].copy_from_slice(&[200, 100, 50, alpha]);
        let mut canvas = before.clone();
        draw(&differences(&before, &after), &mut canvas);
        assert_eq!(canvas[4..8], [200, 100, 50, 255]);
        assert_eq!(canvas[8..], before[8..]);
    }
}

#[test]
fn a_long_series_stays_right() {
    let mut now = picture();
    let mut canvas = vec![0; now.len()];
    draw(&differences(&[], &now), &mut canvas);
    let mut chance = 1_u32;
    let mut next = |below: usize| {
        chance = chance.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (chance >> 8) as usize % below
    };
    for step in 0..60 {
        let before = now.clone();
        // Now and then all of it, else some pixels anywhere.
        let count = if step % 20 == 19 {
            240_000
        } else {
            next(3_000)
        };
        for _ in 0..count {
            let at = next(240_000) * 4;
            now[at + next(3)] = next(256) as u8;
        }
        draw(&differences(&before, &now), &mut canvas);
        assert!(canvas == now, "step {step}");
    }
}
