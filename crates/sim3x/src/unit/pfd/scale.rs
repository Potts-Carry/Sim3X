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

/// How much further out the numbers over the view outside stand on the full screen, pixels.
const WIDER_PX: f32 = 7.0;

/// How much of what lies `below` the aircraft symbol is seen, pixels: all of it near the
/// symbol, and nothing where the roll scale and the slip ball begin.
fn seen(below: f32) -> f32 {
    let [above, under] = FADES_PX;
    let [begins, gone] = if below < 0.0 { above } else { under };
    ((gone - below.abs()) / (gone - begins)).clamp(0.0, 1.0)
}

/// How far beside the symbol the numbers of a line stand, pixels, if it has any: with what
/// is outside each five degrees, and on the closer plain scale each ten.
fn beside(step: i16, horizon: &Horizon, wide: bool) -> Option<f32> {
    let wider = if wide { WIDER_PX } else { 0.0 };
    match (step.rem_euclid(4), horizon.seen) {
        (0, true) => Some(60.5 + wider),
        (2, true) => Some(34.0 + wider),
        (0, false) => Some(72.5),
        _ => None,
    }
}

/// A line each two and a half degrees, the longer ones numbered.
pub(super) fn draw(ui: &mut Ui<'_, '_, Act>, horizon: &Horizon, wide: bool) {
    for step in -STEPS..=STEPS {
        let up_deg = f32::from(step) * STEP_DEG;
        let below = horizon.below(up_deg);
        let seen = seen(below);
        // The horizon itself is drawn from side to side.
        if step == 0 || seen <= 0.0 {
            continue;
        }
        let white = Theme::with_alpha(Theme::WHITE, (255.0 * seen) as u8);
        let (half, thick) = match step.rem_euclid(4) {
            0 => (36.0, 1.7),
            2 => (20.0, 1.6),
            _ => (13.0, 1.3),
        };
        let end = |side: f32| horizon.turned(side * half, below);
        if step.rem_euclid(4) == 0 {
            let toward = below + f32::from(step.signum()) * HOOK_PX;
            let hook = |side: f32| horizon.turned(side * half, toward);
            let bent = [hook(-1.0), end(-1.0), end(1.0), hook(1.0)];
            ui.canvas.path(&bent, thick, white);
        } else {
            ui.canvas.line(end(-1.0), end(1.0), thick, white);
        }
        let Some(beside) = beside(step, horizon, wide) else {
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
