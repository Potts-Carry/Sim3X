//! The outline of a readout, whose outer corners are round.

use sim_glass::{Point, pt};

/// Radius of a round corner.
pub(super) const ROUND: f32 = 3.0;
/// A corner that stays sharp.
pub(super) const SHARP: f32 = 0.0;

/// The outline through `corners`, each cut off by the radius beside it.
pub(super) fn outline(corners: &[(Point, f32)]) -> Vec<Point> {
    let before = corners.iter().cycle().skip(corners.len().saturating_sub(1));
    let after = corners.iter().cycle().skip(1);
    let mut outline = Vec::with_capacity(3 * corners.len());
    for (((corner, radius), (before, _)), (after, _)) in corners.iter().zip(before).zip(after) {
        if *radius <= 0.0 {
            outline.push(*corner);
            continue;
        }
        let toward = |other: &Point, px: f32| {
            let (x, y) = (other.x - corner.x, other.y - corner.y);
            let share = px / x.hypot(y).max(px);
            pt(corner.x + x * share, corner.y + y * share)
        };
        let (from, to) = (toward(before, *radius), toward(after, *radius));
        // An arc of a right angle passes the corner this near to it.
        let (x, y) = ((from.x + to.x) / 2.0, (from.y + to.y) / 2.0);
        let past = pt(
            corner.x + (x - corner.x) * 0.586,
            corner.y + (y - corner.y) * 0.586,
        );
        outline.extend([from, past, to]);
    }
    outline
}
