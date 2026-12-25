//! The ground along the track, seen from the side.

use sim_glass::{Align, Point, Rect, Rgba8, Theme, Ui, pt};

use super::super::super::View;
use super::super::super::act::Act;
use super::super::super::style::bold;
use super::super::layers::{Bands, NOT_COVERED};

/// Places the ground is sampled at.
const SAMPLES: u8 = 96;
/// The ground, at the highest that is shown and at the foot of the plot.
const SOIL: [Rgba8; 2] = [Rgba8::rgb(236, 158, 84), Rgba8::rgb(252, 214, 98)];
/// Slices the ground is shaded in.
const SHADES: u8 = 12;
/// The sky, from its top to the foot of the plot.
const SKY: [Rgba8; 2] = [Rgba8::rgb(0, 76, 152), Rgba8::rgb(0, 122, 196)];
/// Room for the aircraft before the ground beneath it, pixels.
const NOSE: f32 = 16.0;

/// The heights and the distances the plot spans.
struct Scale {
    plot: Rect,
    floor: f64,
    top: f64,
    /// Feet from one line to the next.
    grain: f64,
    range_nm: f64,
}

impl Scale {
    fn of(plot: Rect, [lowest, highest]: [f64; 2], range_nm: f64) -> Self {
        let grain = [500.0, 1_000.0, 2_000.0, 5_000.0, 10_000.0]
            .into_iter()
            .find(|grain| (highest - lowest) / grain < 7.0)
            .unwrap_or(10_000.0);
        // The lowest and the highest line stand clear of the plot's edges.
        let floor = (lowest / grain).floor() * grain - grain * 0.2;
        let top = (highest * 1.05 / grain).ceil() * grain + grain * 0.2;
        Self {
            plot,
            floor,
            top: top.max(floor + grain * 1.4),
            grain,
            range_nm,
        }
    }

    fn y(&self, ft: f64) -> f32 {
        let part = (ft - self.floor) / (self.top - self.floor);
        self.plot.bottom() - self.plot.h * part as f32
    }

    fn x(&self, nm: f64) -> f32 {
        self.plot.x + NOSE + (self.plot.w - NOSE) * (nm / self.range_nm) as f32
    }
}

/// The ground along the track, with the aircraft at its altitude at the left. Only what of
/// it stands in a band has the band's colour.
pub(in super::super) fn draw(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, area: Rect, range_nm: f64) {
    ui.canvas.fill(area, Theme::BLACK);
    let (Some(fix), Some(bands)) = (view.suite.sensed.gps, Bands::of(view.suite)) else {
        return;
    };
    let plot = Rect::new(area.x + 44.0, area.y, area.w - 44.0, area.h - 20.0);
    let [top, foot] = SKY;
    ui.canvas.shade(plot, top, foot);
    let step = range_nm / f64::from(SAMPLES - 1);
    let heights: Vec<Option<f64>> = (0..SAMPLES)
        .map(|index| {
            let at = fix.at.moved(fix.track_deg, f64::from(index) * step);
            view.db.terrain_ft(at)
        })
        .collect();
    let known = heights.iter().copied().flatten();
    let highest = known.clone().fold(fix.altitude_ft, f64::max);
    // Where nothing is known the plot spans the aircraft's own height.
    let lowest = known.clone().fold(f64::INFINITY, f64::min).min(highest);
    let scale = Scale::of(plot, [lowest, highest], range_nm);
    ui.clip(plot, |ui| {
        gaps(ui, &scale, &heights);
        lines(ui, &scale);
        let from = known.fold(scale.floor, f64::max);
        for (foot, colour) in soil(scale.floor, from).chain(bands.listed()) {
            standing(ui, &scale, &heights, (foot.max(scale.floor), colour));
        }
        let ridge = heights.iter().zip(0_u8..);
        let ridge = ridge.map(|(ft, index)| {
            let x = scale.x(f64::from(index) * step);
            ft.map(|ft| pt(x, scale.y(ft)))
        });
        let ridge: Vec<Option<Point>> = ridge.collect();
        for part in ridge.split(Option::is_none) {
            let part: Vec<Point> = part.iter().copied().flatten().collect();
            if part.len() > 1 {
                ui.canvas.path(&part, 1.2, Theme::BLACK);
            }
        }
    });
    axes(ui, area, &scale);
    aircraft(ui, pt(plot.x + 2.0, scale.y(fix.altitude_ft)));
}

/// The slices of the ground from the lowest on: where each begins, and its colour.
fn soil(floor: f64, highest: f64) -> impl Iterator<Item = (f64, Rgba8)> {
    let [top, foot] = SOIL;
    (0..SHADES).map(move |slice| {
        let part = f32::from(slice) / f32::from(SHADES);
        let from = floor + (highest - floor) * f64::from(part);
        (from, Theme::mix(foot, top, part))
    })
}

/// Where the height of the ground is not known, from the foot of the plot to its top: the
/// ground may reach anywhere.
fn gaps(ui: &mut Ui<'_, '_, Act>, scale: &Scale, heights: &[Option<f64>]) {
    let step = scale.range_nm / f64::from(SAMPLES - 1);
    let x = |sample: u8| scale.x(f64::from(sample) * step);
    let mut begun = None;
    for (index, pair) in (0_u8..).zip(heights.windows(2)) {
        let last = index + 2 == SAMPLES;
        let unknown = pair.contains(&None);
        if unknown {
            begun = begun.or(Some(index));
        }
        let end = if unknown { index + 1 } else { index };
        if let Some(from) = begun.filter(|_| last || !unknown) {
            let (left, right) = (x(from), x(end));
            let gap = Rect::new(left, scale.plot.y, right - left, scale.plot.h);
            ui.canvas.fill(gap, Theme::BLACK);
            ui.canvas.fill(gap, NOT_COVERED);
            begun = None;
        }
    }
}

/// What of the ground stands higher than `from`, in one colour.
fn standing(
    ui: &mut Ui<'_, '_, Act>,
    scale: &Scale,
    heights: &[Option<f64>],
    (from, colour): (f64, Rgba8),
) {
    let step = scale.range_nm / f64::from(SAMPLES - 1);
    let foot = scale.y(from);
    for (index, pair) in (0_u8..).zip(heights.windows(2)) {
        let [Some(a), Some(b)] = pair else { continue };
        if a.max(*b) <= from {
            continue;
        }
        let left = scale.x(f64::from(index) * step);
        let right = scale.x(f64::from(index + 1) * step) + 0.6;
        let slice = [
            pt(left, foot),
            pt(left, scale.y(a.max(from))),
            pt(right, scale.y(b.max(from))),
            pt(right, foot),
        ];
        ui.canvas.polygon(&slice, colour);
    }
}

/// The aircraft: a pointer on the axis, toward where it goes.
fn aircraft(ui: &mut Ui<'_, '_, Act>, at: Point) {
    let body = [
        pt(at.x, at.y - 5.0),
        pt(at.x + 13.0, at.y),
        pt(at.x, at.y + 5.0),
    ];
    ui.canvas
        .edged_polygon(&body, Theme::WHITE, 1.0, Theme::BLACK);
}

/// The heights a line stands for.
fn rows(scale: &Scale) -> impl Iterator<Item = f64> {
    let first = (scale.floor / scale.grain).ceil() * scale.grain;
    let (grain, top) = (scale.grain, scale.top);
    (0_u8..16)
        .map(move |row| first + f64::from(row) * grain)
        .take_while(move |ft| *ft <= top)
}

/// A dotted line across the sky at each height that is named.
fn lines(ui: &mut Ui<'_, '_, Act>, scale: &Scale) {
    let faint = Theme::with_alpha(Theme::WHITE, 120);
    for height in rows(scale) {
        let y = scale.y(height);
        let dots = (scale.plot.w / 8.0) as u16;
        for dot in 0..dots {
            let x = scale.plot.x + f32::from(dot) * 8.0;
            ui.canvas.fill(Rect::new(x, y - 0.5, 2.0, 1.0), faint);
        }
    }
}

/// The heights at the left and the distances beneath, in whole steps.
fn axes(ui: &mut Ui<'_, '_, Act>, area: Rect, scale: &Scale) {
    let plot = scale.plot;
    let [label, unit] = [bold(10.0, Theme::WHITE), bold(7.0, Theme::WHITE)];
    let tick = |ui: &mut Ui<'_, '_, Act>, from: Point, to: Point| {
        ui.canvas.line(from, to, 1.0, Theme::WHITE);
    };
    tick(ui, pt(plot.x, plot.y), pt(plot.x, plot.bottom()));
    tick(
        ui,
        pt(plot.x, plot.bottom()),
        pt(plot.right(), plot.bottom()),
    );
    for height in rows(scale) {
        let y = scale.y(height);
        tick(ui, pt(plot.x - 4.0, y), pt(plot.x, y));
        let between = scale.y(height + scale.grain / 2.0);
        if between > plot.y {
            tick(ui, pt(plot.x - 2.0, between), pt(plot.x, between));
        }
        let at = pt(plot.x - 6.0, y.max(plot.y + 7.0));
        ui.canvas.text(at, label.right(), &format!("{height:.0}"));
    }
    let step = [0.1, 0.2, 0.5, 1.0, 2.0, 5.0, 10.0, 20.0, 50.0, 100.0]
        .into_iter()
        .find(|step| scale.range_nm / step <= 6.0)
        .unwrap_or(200.0);
    let places = (0_u8..=6).map(|index| f64::from(index) * step);
    // The last stands within the page's edge.
    let places = places.filter(|nm| scale.x(*nm) < plot.right() - 16.0);
    let places: Vec<f64> = places.collect();
    let last = places.len().saturating_sub(1);
    for (index, nm) in places.iter().enumerate() {
        let x = scale.x(*nm);
        tick(ui, pt(x, plot.bottom()), pt(x, plot.bottom() + 3.0));
        let at = pt(x, area.bottom() - 9.0);
        let digits = usize::from(step < 1.0 && index > 0);
        let number = format!("{nm:.digits$}");
        let runs = [(label, number.as_str()), (unit, "NM")];
        let ends = index == 0 || index == last;
        let runs = if ends { &runs[..] } else { &runs[..1] };
        ui.canvas.runs(at, Align::Centre, runs);
    }
}
