//! What is chosen of a product: which picture, which altitude, which kind.

use sim_glass::{PageCaps, Rect, Theme, Ui};

use sim3x_avionics::sensed::{AirmetKind, WeatherSlice};

use super::super::super::View;
use super::super::super::act::{Act, Tabs, WeatherChoice};
use super::super::super::forms;
use super::super::super::style::bold;
use super::product::Product;

/// How far the altitudes of the winds aloft are apart, feet, and the highest.
const ALOFT_STEP_FT: u32 = 3_000;
const ALOFT_TOP_FT: u32 = 42_000;

/// The radar pictures shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum RadarChoice {
    /// The region's over the country's.
    Combined,
    /// The country's.
    National,
    /// The region's.
    Regional,
}

const RADARS: [(&str, RadarChoice); 3] = [
    ("Combined", RadarChoice::Combined),
    ("CONUS", RadarChoice::National),
    ("Regional", RadarChoice::Regional),
];

/// The radar pictures this display shows.
pub(super) fn radar(view: &View<'_>) -> RadarChoice {
    let chosen = view.state.tab(Tabs::Sky(WeatherChoice::Radar));
    RADARS
        .get(chosen)
        .map_or(RadarChoice::Combined, |(_, choice)| *choice)
}

/// The kind of advisories for light aircraft shown; all when there is none.
pub(super) fn airmets(view: &View<'_>) -> Option<AirmetKind> {
    let chosen = view.state.tab(Tabs::Sky(WeatherChoice::Airmets));
    AirmetKind::ALL.get(chosen.checked_sub(1)?).copied()
}

/// The altitude at which the winds, or the temperatures, aloft are shown, feet.
pub(super) fn aloft_ft(view: &View<'_>, choice: WeatherChoice) -> f64 {
    let chosen = u32::try_from(view.state.tab(Tabs::Sky(choice))).unwrap_or(0);
    f64::from((chosen * ALOFT_STEP_FT).min(ALOFT_TOP_FT))
}

/// The altitude of a forecast that is shown.
pub(super) fn slice<'a>(
    view: &View<'_>,
    choice: WeatherChoice,
    slices: &'a [WeatherSlice],
) -> Option<&'a WeatherSlice> {
    let last = slices.len().checked_sub(1)?;
    slices.get(view.state.tab(Tabs::Sky(choice)).min(last))
}

fn feet(altitude_ft: f64) -> String {
    if altitude_ft < 1.0 {
        "Surface".to_owned()
    } else {
        format!("{altitude_ft:.0}ft")
    }
}

/// What can be chosen of a product, if anything.
fn options(view: &View<'_>, product: Product) -> Option<(WeatherChoice, Vec<String>)> {
    let weather = view.suite.sensed.weather.as_ref();
    let aloft = || {
        let steps = 0..=ALOFT_TOP_FT / ALOFT_STEP_FT;
        steps.map(|step| feet(f64::from(step * ALOFT_STEP_FT)))
    };
    let slices = |slices: &[WeatherSlice]| slices.iter().map(|s| feet(s.altitude_ft)).collect();
    let (choice, names): (_, Vec<String>) = match product {
        Product::Radar => {
            let names = RADARS.map(|(name, _)| name.to_owned());
            (WeatherChoice::Radar, names.to_vec())
        }
        Product::Winds => (WeatherChoice::Winds, aloft().collect()),
        Product::Temperatures => (WeatherChoice::Temperatures, aloft().collect()),
        Product::Airmets => {
            let kinds = AirmetKind::ALL.map(|kind| kind.name().to_owned());
            let all = std::iter::once("All Types".to_owned());
            (WeatherChoice::Airmets, all.chain(kinds).collect())
        }
        Product::Turbulence => (WeatherChoice::Turbulence, slices(&weather?.turbulence.of)),
        Product::Icing => (WeatherChoice::Icing, slices(&weather?.icing.of)),
        _ => return None,
    };
    (!names.is_empty()).then_some((choice, names))
}

/// Where it is from the corner of the map, and the width of its arrows, pixels.
const BOX: [f32; 4] = [6.5, 5.3, 359.0, 59.0];
const ARROW_W: f32 = 60.0;

/// The box at the top of the page that turns through what can be chosen.
pub(super) fn draw(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, rect: Rect, product: Product) {
    if let Some((choice, names)) = options(view, product) {
        let [x, y, wide, tall] = BOX;
        let at = Rect::new(rect.x + x, rect.y + y, wide, tall);
        turner(
            ui,
            (at, ARROW_W),
            (view.state.tab(Tabs::Sky(choice)), &names),
            |to| Act::Tab(Tabs::Sky(choice), to),
        );
    }
}

/// A name with an arrow on each side to the one before and the one after it, `side_w` wide.
pub(super) fn turner(
    ui: &mut Ui<'_, '_, Act>,
    (rect, side_w): (Rect, f32),
    (now, names): (usize, &[String]),
    turn: impl Fn(usize) -> Act,
) {
    let now = now.min(names.len().saturating_sub(1));
    ui.hit(rect, Act::Nothing);
    let before = now.checked_sub(1);
    let after = (now + 1 < names.len()).then_some(now + 1);
    let turns = [before, after].map(|to| to.map(&turn));
    let middle = forms::turning(ui, rect, side_w, turns);
    let name = names.get(now).map_or("", String::as_str);
    let style = bold(PageCaps::ROW, Theme::WHITE);
    ui.canvas
        .text_fitted(middle.centre(), style, middle.w - 12.0, name);
}
