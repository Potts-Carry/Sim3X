//! What has been typed, on its plate.

use std::cmp::Ordering;

use sim_glass::{PageCaps, Point, Rect, Rgba8, Text, Theme, Ui, pt};

use sim3x_avionics::Suite;

use super::super::act::{Act, Entry, Pad};
use super::super::forms;
use super::super::style::bold;

/// The plate and the field what is typed stands on.
pub(super) const PLATE: Rgba8 = Rgba8::rgb(97, 97, 97);
/// Behind what the next key replaces.
pub(super) const MARK: Rgba8 = Rgba8::rgb(84, 214, 232);

/// What has been typed, before the cursor, under it and after it, with the point where the
/// value has one.
pub(super) fn written(pad: &Pad, suite: &Suite) -> [String; 3] {
    let point = match pad.entry {
        Entry::Frequency(_) | Entry::OwnFrequency(..) => Some(3),
        Entry::Baro if !suite.settings.units.pressure.is_metric() => Some(2),
        _ => None,
    };
    let mut parts = [const { String::new() }; 3];
    let [before, under, after] = &mut parts;
    for (at, letter) in pad.typed.chars().enumerate() {
        if point == Some(at) {
            let part = if at > pad.cursor {
                &mut *after
            } else {
                &mut *before
            };
            part.push('.');
        }
        let part = match at.cmp(&pad.cursor) {
            Ordering::Less => &mut *before,
            Ordering::Equal => &mut *under,
            Ordering::Greater => &mut *after,
        };
        part.push(letter);
    }
    parts
}

/// Letters what has been typed from `left` on, and marks what the next key replaces: all of
/// a value that has not been touched yet, the character under the cursor, or the place after
/// the last. Returns where it ends.
pub(super) fn typed(
    ui: &mut Ui<'_, '_, Act>,
    pad: &Pad,
    parts: [String; 3],
    left: Point,
    (style, mark): (Text, Option<Rgba8>),
) -> f32 {
    let mark = mark.unwrap_or(MARK);
    let tall = style.size * 1.5;
    let block = |x: f32, wide: f32| Rect::new(x, left.y - tall / 2.0, wide, tall);
    let [before, under, after] = parts;
    let marked = style.coloured(Theme::BLACK);
    if pad.fresh {
        let whole = format!("{before}{under}{after}");
        let wide = ui.canvas.width(style, &whole);
        if wide > 0.0 {
            ui.canvas.fill(block(left.x - 7.0, wide + 14.0), mark);
        }
        ui.canvas.text(left, marked, &whole);
        return left.x + wide;
    }
    let at = left.x + ui.canvas.width(style, &before);
    ui.canvas.text(left, style, &before);
    if under.is_empty() {
        let wide = ui.canvas.width(style, "0");
        ui.canvas.fill(block(at + 2.0, wide), mark);
        return at;
    }
    let wide = ui.canvas.width(style, &under);
    ui.canvas.fill(block(at - 1.0, wide + 2.0), mark);
    ui.canvas.text(pt(at, left.y), marked, &under);
    ui.canvas.text(pt(at + wide, left.y), style, &after);
    at + wide + ui.canvas.width(style, &after)
}

/// What is dialled, with its middle at `at`: the value on its plate with its `unit`, a name
/// above it and a note beneath.
pub(super) struct Dialled<'a> {
    pub(super) name: &'a str,
    pub(super) unit: &'a str,
    pub(super) note: &'a str,
    /// The room there is for the name and the note.
    pub(super) wide: f32,
    /// It stands out in green.
    pub(super) lit: bool,
}

impl Dialled<'_> {
    pub(super) fn draw(&self, ui: &mut Ui<'_, '_, Act>, suite: &Suite, pad: &Pad, at: Point) {
        let parts = written(pad, suite);
        let style = bold(PageCaps::DIALLED, Theme::CYAN).left();
        let mut value = ui.canvas.width(style, &parts.concat());
        if !pad.fresh && pad.cursor >= pad.typed.chars().count() {
            // The mark of the next place stands after it.
            value += ui.canvas.width(style, "0") + 2.0;
        }
        let unit = match self.unit {
            "" => 0.0,
            // The degree sign is one of the figures.
            "°" => 8.0 + ui.canvas.width(style, "°"),
            unit => 10.0 + forms::measured_width(ui, style, ("", unit)),
        };
        let plate = Rect::centred(at, (value + unit + 40.0).max(112.0), 41.0);
        ui.canvas.fill(plate, PLATE);
        let left = pt(at.x - (value + unit) / 2.0, at.y);
        let mark = self.lit.then_some(Theme::GREEN);
        typed(ui, pad, parts, left, (style, mark));
        let after = |apart: f32| pt(left.x + value + apart, at.y);
        let style = style.coloured(Theme::WHITE);
        match self.unit {
            "" => {}
            "°" => ui.canvas.text(after(8.0), style, "°"),
            unit => {
                forms::measured_from(ui, after(10.0), style, ("", unit));
            }
        }
        let label = bold(PageCaps::LABEL, Theme::WHITE);
        let above = pt(at.x, at.y - 34.0);
        ui.canvas.text_fitted(above, label, self.wide, self.name);
        let note = bold(PageCaps::ROW, Theme::WHITE);
        let beneath = pt(at.x, at.y + 34.0);
        ui.canvas.text_fitted(beneath, note, self.wide, self.note);
    }
}
