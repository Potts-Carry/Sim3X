//! The plates of the flight instruments that a finger may press. They have a frame and
//! darken toward their foot; what only tells something has neither.

use sim_glass::{Canvas, Rect, Theme};

/// How much of the view behind it a plate takes away at its top and at its foot.
const DARKENS: [f32; 2] = [0.48, 0.92];
/// Radius of its corners.
pub(super) const CORNER: f32 = 7.0;
/// Width of its frame.
pub(super) const EDGE: f32 = 1.5;

/// A plate that stands by itself.
pub(super) fn plate(c: &mut Canvas<'_>, plate: Rect) {
    shaded(c, plate, plate);
}

/// The frame `whole`, of which only the part `plate` is seen and shaded.
pub(super) fn shaded(c: &mut Canvas<'_>, plate: Rect, whole: Rect) {
    darkened(c, (plate, whole), CORNER, DARKENS);
    let shadow = Theme::with_alpha(Theme::BLACK, 215);
    c.rounded(whole.inset(EDGE), CORNER - EDGE, None, Some((1.2, shadow)));
    c.rounded(whole, CORNER, None, Some((EDGE, Theme::EDGE)));
}

/// Takes away from the view behind `plate`, the part that is seen of `whole`, whose corners
/// have the radius `corner`: a share at its top, and more toward its foot.
pub(super) fn darkened(
    c: &mut Canvas<'_>,
    (plate, whole): (Rect, Rect),
    corner: f32,
    [top, foot]: [f32; 2],
) {
    let bands = 12_u8;
    let high = plate.h / f32::from(bands);
    for band in 0..bands {
        let y = plate.y + f32::from(band) * high;
        // The frame is round where the plate ends with it.
        let from_end = (y - whole.y).min(whole.bottom() - y - high).max(0.0);
        let into_corner = (corner - from_end).max(0.0);
        let aside = corner - (corner * corner - into_corner * into_corner).sqrt();
        let share = (f32::from(band) + 0.5) / f32::from(bands);
        c.fill(
            Rect::new(plate.x + aside, y, plate.w - 2.0 * aside, high),
            Theme::with_alpha(Theme::BLACK, ((top + share * (foot - top)) * 255.0) as u8),
        );
    }
}
