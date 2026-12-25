//! The pitch scale.

use sim_glass::{FlightCaps, GroupId, Theme, Ui, pt};

use super::super::act::Act;
use super::super::style::outside;
use super::attitude::Horizon;

/// Between two lines of the scale, degrees.
const STEP_DEG: f32 = 2.5;
/// Steps from the horizon to straight up.
const STEPS: i16 = 36;
/// Where the scale begins to fade and where nothing of it is left, pixels from the aircraft
/// symbol: above it and below it.
const FADES_PX: [[f32; 2]; 2] = [[92.0, 110.0], [66.0, 86.0]];
/// How far the ends of the line of each ten degrees are bent toward the horizon, pixels.
const HOOK_PX: f32 = 4.5;

/// How much of what lies `below` the aircraft symbol is seen, pixels: all of it near the
/// symbol, and nothing where the roll scale and the slip ball begin.
fn seen(below: f32) -> f32 {
    let [above, under] = FADES_PX;
    let [begins, gone] = if below < 0.0 { above } else { under };
    ((gone - below.abs()) / (gone - begins)).clamp(0.0, 1.0)
}

/// How far beside the symbol the numbers of a line stand, pixels, if it has any: with what
/// is outside each five degrees, and on the closer plain scale each ten.
fn beside(step: i16, horizon: &Horizon) -> Option<f32> {
    match (step.rem_euclid(4), horizon.seen) {
        (0, true) => Some(60.5),
        (2, true) => Some(34.0),
        (0, false) => Some(74.0),
        _ => None,
    }
}

/// A line each two and a half degrees, the longer ones numbered.
pub(super) fn draw(ui: &mut Ui<'_, '_, Act>, horizon: &Horizon) {
    for step in -STEPS..=STEPS {
        let up_deg = f32::from(step) * STEP_DEG;
        let below = horizon.below(up_deg);
        let seen = seen(below);
        // The horizon itself is drawn from side to side.
        if step == 0 || seen <= 0.0 {
            continue;
        }
        let white = Theme::with_alpha(Theme::WHITE, (255.0 * seen) as u8);
        let half = match step.rem_euclid(4) {
            0 => 36.0,
            2 => 20.0,
            _ => 13.5,
        };
        let end = |side: f32| horizon.turned(side * half, below);
        if step.rem_euclid(4) == 0 {
            let toward = below + f32::from(step.signum()) * HOOK_PX;
            let hook = |side: f32| horizon.turned(side * half, toward);
            let bent = [hook(-1.0), end(-1.0), end(1.0), hook(1.0)];
            ui.canvas.path(&bent, 2.0, white);
        } else {
            ui.canvas.line(end(-1.0), end(1.0), 2.0, white);
        }
        let Some(beside) = beside(step, horizon) else {
            continue;
        };
        let label = format!("{:.0}", up_deg.abs());
        let style = outside(FlightCaps::MARK, white).of(GroupId::Attitude);
        let edge = Theme::with_alpha(Theme::BLACK, white.a);
        for side in [-1.0_f32, 1.0] {
            let place = horizon.turned(side * beside, below);
            ui.canvas.placed(place, horizon.level(0.0), |c| {
                c.edged_text(pt(0.0, 0.0), style, edge, &label);
            });
        }
    }
}
