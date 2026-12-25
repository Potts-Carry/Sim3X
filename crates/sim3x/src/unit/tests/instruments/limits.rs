//! Where envelope protection has its marks on the roll scale.

use sim_glass::{Rgba8, Theme};

use super::super::painted::Shape;
use super::{Crew, full, hold_attitude, layout, set_up};

/// Where on the roll scale the bars of `colour` stand that lie across it, degrees right of
/// its zero, with the aircraft banked `roll_deg`.
fn across_the_scale(crew: &Crew, colour: Rgba8, roll_deg: f32) -> Vec<f32> {
    let centre = layout().centre;
    let mut marks = crew.painted();
    marks.retain(|mark| mark.colour == colour);
    let bars = marks.iter().filter(|mark| {
        let [a, b, c, _] = mark.at.as_slice() else {
            return false;
        };
        let [long, wide] = [(a, b), (b, c)].map(|(a, b)| (a.x - b.x).hypot(a.y - b.y));
        mark.shape == Shape::Filled && long.max(wide) > 30.0 && long.min(wide) > 4.0
    });
    let mut found: Vec<f32> = bars
        .map(|bar| (bar.middle().x - centre.x, centre.y - bar.middle().y))
        .filter(|(x, y)| (120.0..150.0).contains(&x.hypot(*y)))
        // The scale turns with the sky, against the bank.
        .map(|(x, y)| x.atan2(y).to_degrees() + roll_deg)
        .collect();
    found.sort_by(f32::total_cmp);
    found
}

fn stand_at(found: &[f32], at: [f32; 2]) -> bool {
    let [left, right] = found else { return false };
    (left - at[0]).abs() < 0.5 && (right - at[1]).abs() < 0.5
}

/// It comes on at 45 degrees, and lets go 15 degrees below: 190-02472-00, section 8.10. Only
/// the limit that was crossed goes there: 190-02291-02, section 7 with figure 7-2.
#[test]
fn the_limits_of_the_bank_are_green_and_the_one_crossed_moves_in_while_it_pushes() {
    let ready = Some([-45.0, 45.0]);
    let mut crew = full();
    for (roll, green, yellow) in [
        (0.0_f32, ready, None),
        (35.0, ready, None),
        (-35.0, ready, None),
        (50.0, None, Some([-45.0, 30.0])),
        (0.0, ready, None),
        (-50.0, None, Some([-30.0, 45.0])),
    ] {
        hold_attitude(&mut crew, f64::from(roll), 3.0);
        for (colour, wanted) in [(Theme::GREEN, green), (Theme::YELLOW, yellow)] {
            let found = across_the_scale(&crew, colour, roll);
            let right = wanted.map_or(found.is_empty(), |at| stand_at(&found, at));
            assert!(right, "banked {roll}: {found:?} in {colour:?}");
        }
    }
}

/// Figure 7-2 of 190-02291-02: the scale stands still and its pointer goes to the left in a
/// bank to the right, so the limit that was crossed is at the left.
#[test]
fn with_the_pointer_of_the_sky_the_limit_it_has_passed_moves_in() {
    let mut crew = full();
    set_up(&mut crew, |pfd| pfd.sky_pointer = true);
    for (roll, wanted) in [(50.0, [-30.0, 45.0]), (-50.0, [-45.0, 30.0])] {
        hold_attitude(&mut crew, roll, 3.0);
        let found = across_the_scale(&crew, Theme::YELLOW, 0.0);
        assert!(stand_at(&found, wanted), "banked {roll}: {found:?}");
    }
}
