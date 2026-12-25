//! The temperatures of the cylinders, and what lean assist says of them.

use sim_glass::{Canvas, GroupId, Lost, PageCaps, Rect, Rgba8, Theme, Ui, pt};

use sim3x_avionics::aircraft::{BandKind, EngineLimits};
use sim3x_avionics::suite::engine::LeanAssist;

use super::super::super::View;
use super::super::super::act::Act;
use super::super::super::eis::{
    BAND, LINE, PEAK, band_colour, column as rising, delta, deviation, judged, upright,
};
use super::super::super::style::bold;
use super::super::chart_frame::dotted;

/// A column at its edges and along its middle, before its cylinder has peaked and after.
const COLUMN: [Rgba8; 2] = [Rgba8::rgb(0, 168, 0), Theme::GREEN];
const PEAKED: [Rgba8; 2] = [Rgba8::rgb(0, 168, 168), PEAK];
/// The letters of a peak.
const FAINT: Rgba8 = Rgba8::rgb(158, 164, 170);

/// One cylinder of the graph.
struct Cylinder {
    /// The middle and the width of its column.
    x: f32,
    wide: f32,
    index: usize,
    egt_f: Option<f64>,
    cht_f: Option<f64>,
    peak_f: Option<f64>,
}

/// The exhaust temperatures as columns with a line for each head's, and with lean assist
/// on, how far each is from its peak.
pub(crate) fn cylinders(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, area: Rect) {
    let limits = &view.suite.aircraft.engine;
    let sensors = &view.suite.sensed.engine;
    let lean = view.suite.engine.lean.as_ref();
    let label = bold(PageCaps::LABEL, Theme::WHITE);
    let whole = Rect::new(area.x + 10.0, area.y + 34.0, area.w - 20.0, area.h - 60.0);
    let plot = Rect::new(whole.x + BAND, whole.y, whole.w * 0.907 - BAND, whole.h);
    let c = &mut *ui.canvas;
    c.text(pt(area.x, area.y + 19.0), label.left(), "CHT");
    c.text(pt(area.right() - 2.0, area.y + 19.0), label.right(), "°F");
    scale(c, (whole, plot), limits);
    let foot = plot.bottom() + 13.0;
    let right = pt(area.right() - 2.0, foot);
    if lean.is_some() {
        let style = label.coloured(PEAK);
        c.text(pt(area.x - 5.0, foot), style.left(), "LEAN");
        let name = delta(c, pt(right.x - 36.0, foot), 10.5);
        c.text(pt(name, foot), style.left(), "EGT");
    } else {
        c.text(right, label.right(), "EGT");
    }
    // The first stands farther from the bands than the last from the end of the grid, which
    // leaves room for the word at the left.
    let wide = whole.w * 0.745 / sensors.egt_f.len() as f32;
    let readings = sensors.egt_f.iter().zip(&sensors.cht_f).enumerate();
    for (index, (egt, cht)) in readings {
        let cylinder = Cylinder {
            x: whole.x + whole.w * 0.12 + wide * (index as f32 + 0.5),
            wide,
            index,
            egt_f: *egt,
            cht_f: *cht,
            peak_f: lean.and_then(|lean| lean.cylinders.get(index)?.peak_f),
        };
        column(c, plot, limits, &cylinder);
        heads(c, (plot, area.y + 19.0), limits, &cylinder, view.now_s);
        exhaust(c, foot, limits, &cylinder, lean, view.now_s);
    }
}

/// The frame of the graph with the bands of the heads' temperature at its left side, its
/// grid, and the limits across it.
fn scale(c: &mut Canvas<'_>, (whole, plot): (Rect, Rect), limits: &EngineLimits) {
    let y = |v: f64| plot.bottom() - plot.h * limits.cht.fraction(v) as f32;
    let (top, foot) = (whole.y, whole.bottom());
    for part in [0.25, 0.5, 0.75] {
        let at = foot - plot.h * part;
        c.line(pt(plot.x, at), pt(plot.right(), at), LINE, Theme::EDGE);
    }
    let short = whole.right() - whole.w * 0.048;
    for line in [
        [pt(whole.x, foot), pt(whole.x, top)],
        [pt(whole.x, top), pt(plot.right(), top)],
        [pt(short, top), pt(whole.right(), top)],
        [pt(whole.right(), top), pt(whole.right(), foot)],
        [pt(whole.right(), foot), pt(plot.x, foot)],
    ] {
        c.line(line[0], line[1], LINE, Theme::WHITE);
    }
    for band in &limits.cht.bands {
        let Some(colour) = band_colour(band.kind) else {
            continue;
        };
        let (from, to) = (y(band.from), y(band.to));
        upright(c, Rect::new(whole.x, to, BAND, from - to), colour);
        if band.kind != BandKind::Normal {
            c.line(pt(plot.x, from), pt(plot.right(), from), LINE, colour);
        }
    }
}

/// The exhaust temperature as a column, in the outline of its peak.
fn column(c: &mut Canvas<'_>, plot: Rect, limits: &EngineLimits, cylinder: &Cylinder) {
    let (x, half) = (cylinder.x, cylinder.wide * 0.333);
    let up_to = |v: f64| {
        let top = plot.bottom() - plot.h * limits.egt.fraction(v) as f32;
        Rect::new(x - half, top, half * 2.0, plot.bottom() - top)
    };
    dotted(c, &[pt(x, plot.y), pt(x, plot.bottom())], LINE, Theme::RULE);
    if let Some(egt) = cylinder.egt_f {
        let peaked = cylinder.peak_f.is_some();
        rising(c, up_to(egt), if peaked { PEAKED } else { COLUMN });
    } else {
        let place = Rect::new(x - half, plot.y, half * 2.0, plot.h);
        c.lost(place, Lost::GAUGE, |_| {});
    }
    if let Some(peak) = cylinder.peak_f {
        let outline = up_to(peak);
        c.frame(outline, 1.2, PEAK);
        let at = pt(x, outline.y - 11.0);
        c.text(at, bold(PageCaps::LABEL, FAINT), &format!("{peak:.0}"));
    }
    let number = (cylinder.index + 1).to_string();
    let at = pt(x, plot.bottom() - 9.0);
    c.text(at, bold(PageCaps::SMALL, Theme::BLACK), &number);
}

/// The temperature of the cylinder's head: a line on the graph and its figure above.
fn heads(
    c: &mut Canvas<'_>,
    (plot, top): (Rect, f32),
    limits: &EngineLimits,
    cylinder: &Cylinder,
    now_s: f64,
) {
    let (x, half) = (cylinder.x, cylinder.wide * 0.453);
    let Some(cht) = cylinder.cht_f else {
        c.lost(Rect::centred(pt(x, top), 28.0, 14.0), Lost::GAUGE, |_| {});
        return;
    };
    let y = plot.bottom() - plot.h * limits.cht.fraction(cht) as f32;
    let line = Rect::centred(pt(x, y), half * 2.0, 6.6);
    c.fill(line.inset(-1.0), Theme::BLACK);
    c.fill(line, Theme::WHITE);
    let (colour, hidden) = judged(&limits.cht, cht, now_s);
    if !hidden {
        let style = bold(PageCaps::LABEL, colour).of(GroupId::Engine);
        c.text(pt(x, top), style, &format!("{cht:.0}"));
    }
}

/// The exhaust temperature beneath a column, or how far it is from its peak: the first to
/// peak stands in a solid box and the last in a hollow one.
fn exhaust(
    c: &mut Canvas<'_>,
    y: f32,
    limits: &EngineLimits,
    cylinder: &Cylinder,
    lean: Option<&LeanAssist>,
    now_s: f64,
) {
    let at = pt(cylinder.x, y);
    let Some(egt) = cylinder.egt_f else {
        c.lost(Rect::centred(at, 28.0, 14.0), Lost::GAUGE, |_| {});
        return;
    };
    let (Some(lean), Some(peak)) = (lean, cylinder.peak_f) else {
        let (colour, hidden) = judged(&limits.egt, egt, now_s);
        if !hidden {
            let style = bold(PageCaps::LABEL, colour).of(GroupId::Engine);
            c.text(at, style, &format!("{egt:.0}"));
        }
        return;
    };
    let is = |which: Option<u8>| which.is_some_and(|which| usize::from(which) == cylinder.index);
    let plate = Rect::centred(at, cylinder.wide * 0.815, 16.5);
    let style = bold(PageCaps::LABEL, PEAK).of(GroupId::Engine);
    let text = deviation(egt - peak);
    if is(lean.first()) {
        c.fill(plate, PEAK);
        c.text(at, style.coloured(Theme::BLACK), &text);
        return;
    }
    if is(lean.last()) {
        c.frame(plate, 1.5, PEAK);
    }
    c.text(at, style, &text);
}
