//! The strip along the foot of a map while something on it is looked at.

use sim_glass::{ButtonLook, PageCaps, Point, Rect, Theme, Ui, pt};

use sim3x_avionics::earth::{LatLon, wrap_360};

use super::super::super::View;
use super::super::super::act::{Act, MapAct, PointFor, Popup};
use super::super::super::forms;
use super::super::super::popup::mark_here;
use super::super::super::position;
use super::super::super::style::{bold, compass, distance, plain, signed};
use super::found::Feature;

/// A map this wide has room for the way there between the two boxes; on others it stands
/// beneath the name.
const WIDE: f32 = 600.0;
/// Height of the strip on a wide map and on others, pixels.
const HEIGHT: [f32; 2] = [74.0, 93.0];
/// Between the strip and what is on it, pixels.
const ROUND: f32 = 4.0;
/// Height of the box with the name, and width of the arrows beside it.
const NAME: [f32; 2] = [67.0, 67.5];
/// The part of the width that the box with the name has, and the one with the place of
/// the pointer.
const SHARES: [f32; 2] = [0.652, 0.32];
/// Width of the latter on a wide map.
const PLACE_W: f32 = 164.0;
/// A box for the place has letters of the full height from this width on: page 148 has, and
/// page 205, beside the products of the weather, has not.
const LETTERED_FULL: f32 = 160.0;
/// How far the two lines of a box are beneath its top, pixels.
const LINES: [f32; 2] = [17.0, 44.0];

const fn is_wide(wide: f32) -> bool {
    wide >= WIDE
}

/// How high the strip is on a map `wide` pixels wide.
pub(super) const fn height(wide: f32) -> f32 {
    let [on_wide, on_others] = HEIGHT;
    if is_wide(wide) { on_wide } else { on_others }
}

/// The strip: what is looked at, of `more` things there, the way to it from `start` and its
/// place `on` the ground.
pub(super) fn draw(
    ui: &mut Ui<'_, '_, Act>,
    view: &View<'_>,
    strip: Rect,
    looked_at: (Option<&Feature<'_>>, bool),
    (start, on): (Option<LatLon>, LatLon),
) {
    ui.canvas.fill(strip, Theme::WINDOW);
    let edge = [pt(strip.x, strip.y), pt(strip.right(), strip.y)];
    ui.canvas.path(&edge, 1.5, Theme::EDGE);
    ui.hit(strip, Act::Nothing);
    let ([tall, _], [name_share, place_share]) = (NAME, SHARES);
    let top = strip.y + ROUND;
    if is_wide(strip.w) {
        let named = Rect::new(strip.x + ROUND, top, strip.w * 0.5 - ROUND, tall);
        let place = Rect::new(strip.right() - ROUND - PLACE_W, top, PLACE_W, tall);
        name(ui, view, named, looked_at);
        whereabouts(ui, view, place, on);
        let between = Rect::new(named.right(), top, place.x - named.right(), tall);
        way(ui, view, start, on, |at| match at {
            Told::Bearing => pt(between.centre().x - 18.0, top + 19.5),
            Told::Distance => pt(between.right() - 17.0, top + 19.5),
            Told::Time => pt(between.centre().x + 42.0, top + 49.5),
        });
    } else {
        let named = Rect::new(strip.x + ROUND, top, strip.w * name_share - ROUND, tall);
        let wide = strip.w * place_share;
        let tall = strip.h - 2.0 * ROUND;
        let place = Rect::new(strip.right() - ROUND - wide, top, wide, tall);
        name(ui, view, named, looked_at);
        whereabouts(ui, view, place, on);
        let y = strip.bottom() - 10.5;
        way(ui, view, start, on, |at| match at {
            Told::Bearing => pt(strip.x + 51.5, y),
            Told::Distance => pt(strip.x + named.w * 0.52 + ROUND, y),
            Told::Time => pt(named.right() - 6.0, y),
        });
    }
}

/// The kind and the name of the feature, between the arrows that turn to the others at the
/// same place.
fn name(
    ui: &mut Ui<'_, '_, Act>,
    view: &View<'_>,
    cell: Rect,
    (feature, more): (Option<&Feature<'_>>, bool),
) {
    let [_, arrow_w] = NAME;
    let turns = [-1, 1].map(|by| more.then_some(Act::Map(MapAct::TurnFeature(by))));
    let middle = forms::turning(ui, cell, arrow_w, turns);
    let (kind, words) = feature.map_or_else(|| ("Map", "No Feature".to_owned()), Feature::named);
    let x = middle.centre().x;
    let mut line = |y: f32, colour, words: &str| {
        let style = bold(PageCaps::ROW, colour);
        ui.canvas
            .text_fitted(pt(x, y), style, middle.w - 10.0, words);
    };
    // A waypoint is only called by its name.
    if let Some(Feature::Point(point)) = feature {
        line(cell.centre().y, Theme::WHITE, &point.ident);
    } else {
        let [upper, lower] = LINES.map(|down| cell.y + down);
        line(upper, Theme::WHITE, kind);
        line(lower, Theme::CYAN, &words);
    }
    let Some(feature) = feature else { return };
    let act = match feature {
        Feature::Point(point) => Act::Take(PointFor::Look, Box::new((*point).clone())),
        Feature::Sky(part) => part.open(view.db),
        _ => Act::Open(Popup::Feature(Box::new(feature.told()))),
    };
    ui.hit(middle, act);
}

/// Hours, minutes and seconds.
fn time_to(seconds: f64) -> String {
    let whole = seconds.max(0.0).round() as u64;
    format!(
        "{:02}:{:02}:{:02}",
        whole / 3_600,
        whole / 60 % 60,
        whole % 60
    )
}

/// What is told of the way to a place.
#[derive(Debug, Clone, Copy)]
enum Told {
    Bearing,
    Distance,
    Time,
}

/// Bearing, distance and time from `start`, each ending where `ends` has it.
fn way(
    ui: &mut Ui<'_, '_, Act>,
    view: &View<'_>,
    start: Option<LatLon>,
    on: LatLon,
    ends: impl Fn(Told) -> Point,
) {
    let Some(start) = start else { return };
    let suite = view.suite;
    let bearing = wrap_360(start.course_deg(on) - suite.flight.variation_deg);
    let nm = start.distance_nm(on);
    let speed = suite.sensed.gps.map_or(0.0, |fix| fix.ground_speed_kt);
    let time = if speed > 5.0 {
        time_to(nm / speed * 3_600.0)
    } else {
        "__:__:__".to_owned()
    };
    let style = bold(PageCaps::ROW, Theme::WHITE);
    for (told, figure, unit) in [
        (Told::Bearing, compass(bearing), "°M"),
        (Told::Distance, distance(nm), "NM"),
    ] {
        forms::measured(ui, ends(told), style, (&figure, unit));
    }
    ui.canvas.text(ends(Told::Time), style.right(), &time);
}

/// The place of the pointer and the height of the ground there; pressing it stores a
/// waypoint.
fn whereabouts(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, button: Rect, on: LatLon) {
    ui.button_body(button, ButtonLook::default());
    let lines = position::written(on, view.suite.settings.position);
    // The guide has it white where it is one end of a measured distance.
    let colour = if view.state.map.measuring {
        Theme::WHITE
    } else {
        Theme::CYAN
    };
    let row = bold(PageCaps::ROW, colour);
    let widest = |ui: &mut Ui<'_, '_, Act>, style| {
        let widths = lines.iter().map(|line| ui.canvas.width(style, line));
        widths.fold(0.0, f32::max)
    };
    // Beside a column of tabs there is less room, and a grid's lines are longer than those
    // in degrees.
    let styles = [row, row.sized(PageCaps::LABEL)];
    let largest = usize::from(button.w < LETTERED_FULL);
    let fits = styles
        .into_iter()
        .skip(largest)
        .find(|style| widest(ui, *style) <= button.w - 20.0);
    let style = fits.unwrap_or_else(|| plain(PageCaps::LABEL, colour));
    let x = button.centre().x;
    let is_low = button.h <= NAME[0];
    let (middle, apart, under) = if is_low {
        (22.2, 17.0, 55.0)
    } else {
        (28.0, 15.5, 67.5)
    };
    position::letter(ui.canvas, pt(x, button.y + middle), style, apart, &lines);
    let elevation = view.db.terrain_ft(on);
    let height = elevation.map_or_else(|| "___".to_owned(), |ft| signed(format!("{ft:.0}")));
    let after = ui.canvas.width(row, " MSL") / 2.0;
    let figure = ui.canvas.width(row, &height) / 2.0 + 4.0;
    let at = pt(x - after + figure, button.y + under);
    forms::measured(ui, at, row, (&height, "FT"));
    ui.canvas.text(at, row.left(), " MSL");
    ui.hit(button, mark_here(view, on));
}
