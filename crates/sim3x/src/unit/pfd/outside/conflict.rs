//! The ground that an alert is about, shaded where it is seen.

use sim_glass::{Point, Rgba8, Theme, Ui};

use sim3x_avionics::suite::hazards::{HazardAlert, HazardKind};

use super::super::super::act::Act;
use super::super::super::cache::Relief;
use super::super::Scene;
use super::super::eye::Eye;
use super::danger;

/// Bearings looked along to each side of the nose, and the step between them, degrees.
const SIDE: i16 = 34;
const STEP_DEG: f64 = 1.5;
/// Places looked at along a bearing, and the step between them, nautical miles.
const LOOKS: u8 = 60;
const LOOK_NM: f64 = 0.075;
/// Ground this little lower than the place of the alert, or than the aircraft, threatens as
/// much, feet.
const AS_HIGH_FT: f64 = 100.0;

/// From where to where the ground of one bearing threatens, degrees above the level.
type Span = [f64; 2];

/// The part of the ground along the true `bearing` that is seen and as high as `from_ft`.
fn span(relief: &Relief, eye: &Eye, bearing: f64, from_ft: f64) -> Option<Span> {
    let up_deg = |nm: f64, ft: f64| Eye::up_deg(nm, ft - eye.altitude_ft);
    let mut seen_deg = -90.0;
    let mut before: Option<(f64, f64)> = None;
    let mut span: Option<Span> = None;
    for look in 1..=LOOKS {
        let nm = f64::from(look) * LOOK_NM;
        let Some(ground_ft) = relief.ground_ft(eye.at.moved(bearing, nm)) else {
            continue;
        };
        let up = up_deg(nm, ground_ft);
        // What is lower than nearer ground lies hidden behind it.
        if up > seen_deg && ground_ft >= from_ft {
            // It becomes as high somewhere between the last place and this one.
            let risen = before.filter(|(_, ft)| *ft < from_ft);
            let foot = risen.map_or(up, |(nm_before, ft)| {
                let part = (from_ft - ft) / (ground_ft - ft);
                up_deg(nm_before + (nm - nm_before) * part, from_ft)
            });
            let foot = span.map_or_else(|| foot.max(seen_deg), |[foot, _]| foot);
            span = Some([foot, up]);
        }
        seen_deg = f64::max(seen_deg, up);
        before = Some((nm, ground_ft));
    }
    span
}

/// The slices between neighbouring bearings on which the ground threatens, as they appear.
fn slices(relief: &Relief, eye: &Eye, from_ft: f64) -> Vec<[Point; 4]> {
    let looks = (-SIDE..=SIDE).map(|step| {
        let right = f64::from(step) * STEP_DEG;
        let span = span(relief, eye, eye.bearing(right), from_ft)?;
        let [foot, top] = span.map(|up| eye.sight(right, up));
        Some([foot?, top?])
    });
    let looks: Vec<Option<[Point; 2]>> = looks.collect();
    let pairs = looks.windows(2).filter_map(|pair| match pair {
        [Some([foot, top]), Some([next_foot, next_top])] => {
            Some([*foot, *top, *next_top, *next_foot])
        }
        _ => None,
    });
    pairs.collect()
}

/// Shades the ground that `alert` is about in the colour of its urgency.
pub(super) fn draw(ui: &mut Ui<'_, '_, Act>, scene: &Scene<'_>, eye: &Eye) {
    let alert = scene.suite.hazards.terrain;
    let about_ground = |alert: &HazardAlert| alert.kind == HazardKind::Terrain;
    let Some(alert) = alert.filter(about_ground) else {
        return;
    };
    let relief = &scene.cache.warned;
    let Some(met_ft) = alert.at.and_then(|at| relief.ground_ft(at)) else {
        return;
    };
    let from_ft = met_ft.min(eye.altitude_ft) - AS_HIGH_FT;
    let shade: Rgba8 = Theme::with_alpha(danger(alert.level), 150);
    for slice in slices(relief, eye, from_ft) {
        ui.canvas.polygon(&slice, shade);
    }
}
