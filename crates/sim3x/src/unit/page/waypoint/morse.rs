//! The code a station sends, in dots and dashes.

use sim_glass::{Canvas, Point, Rect, Theme};
use sim3x_avionics::morse;

/// Length of a dot, pixels.
const DOT: f32 = 3.0;
/// Between two parts of a letter.
const GAP: f32 = 3.0;
/// Between two letters.
const LETTER_GAP: f32 = 10.0;

/// Where each dot and dash of `ident` begins and how long it is, from zero, and the length
/// of the whole.
fn parts(ident: &str) -> (Vec<(f32, f32)>, f32) {
    let mut parts = Vec::new();
    let mut x = 0.0;
    for letter in ident.chars() {
        for part in morse::code(letter).chars() {
            let long = if part == '-' { 3.0 * DOT } else { DOT };
            parts.push((x, long));
            x += long + GAP;
        }
        x += LETTER_GAP - GAP;
    }
    (parts, (x - LETTER_GAP).max(0.0))
}

/// Draws the code of `ident` so that it ends at `right`. Returns how long it is.
pub(super) fn draw(canvas: &mut Canvas<'_>, right: Point, ident: &str) -> f32 {
    let (parts, whole) = parts(ident);
    for (x, long) in parts {
        let part = Rect::new(right.x - whole + x, right.y - 1.5, long, DOT);
        canvas.fill(part, Theme::WHITE);
    }
    whole
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dash_is_three_dots_long_and_letters_stand_apart() {
        // N is a dash and a dot, E a dot.
        let (sent, whole) = parts("NE");
        assert_eq!(sent, [(0.0, 9.0), (12.0, 3.0), (25.0, 3.0)]);
        assert_eq!(whole, 28.0);
    }
}
