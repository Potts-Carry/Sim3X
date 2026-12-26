//! The ground along the track, seen from the side.

use sim_glass::{PageCaps, Point, Rect, Rgba8, Theme, Ui, pt};

use super::super::super::View;
use super::super::super::act::Act;
use super::super::super::forms;
use super::super::super::style::{bold, signed};
use super::super::layers::{Bands, NOT_COVERED};

/// Places the ground is sampled at.
const SAMPLES: u8 = 120;
/// The ground, at the highest that is shown and at the foot of the plot.
const SOIL: [Rgba8; 2] = [Rgba8::rgb(236, 158, 84), Rgba8::rgb(252, 214, 98)];
/// Slices the ground is shaded in.
const SHADES: u8 = 12;
/// The sky, from its top to the foot of the plot.
const SKY: [Rgba8; 2] = [Rgba8::rgb(0, 76, 152), Rgba8::rgb(0, 122, 196)];
/// The heights, their marks and what is left of them of the page's edge, pixels.
const HEIGHTS: f32 = 61.0;
/// The distances and their marks, pixels.
const DISTANCES: f32 = 22.0;
/// From the axis to where the aircraft is: the ground there lies behind it, pixels.
const BEHIND: f32 = 20.0;
/// What the range of the map measures along the ground, pixels.
const RANGE_PX: f64 = 77.0;
/// How far above and beneath the aircraft the plot reaches at a range of five nautical miles,
/// how much farther each time the range is twice as large, and the least, which keeps what
/// has a colour in sight, feet.
const REACH_FT: [f64; 3] = [3_180.0, 650.0, 1_250.0];

/// The heights and the distances the plot spans.
struct Scale {
    plot: Rect,
    floor: f64,
    top: f64,
    /// The lowest height that is named: no lower than the sea or the ground is.
    named_ft: f64,
    /// Feet from one line to the next.
    grain: f64,
    /// Pixels to a nautical mile.
    per_nm: f64,
}

impl Scale {
    /// The aircraft at `altitude_ft` stands in the middle of the plot's height, as terrain
    /// matters by how it stands to the aircraft.
    fn of(plot: Rect, altitude_ft: f64, scale_nm: f64) -> Self {
        let [at_five, by_twice, least] = REACH_FT;
        let reach = (at_five + by_twice * (scale_nm / 5.0).log2()).max(least);
        let grain = [500.0, 1_000.0, 2_000.0, 5_000.0]
            .into_iter()
            .find(|grain| 2.0 * reach / grain < 8.0)
            .unwrap_or(10_000.0);
        Self {
            plot,
            floor: altitude_ft - reach,
            top: altitude_ft + reach,
            named_ft: 0.0,
            grain,
            per_nm: RANGE_PX / scale_nm,
        }
    }

    /// The distance ahead of the aircraft that a sample looks at.
    fn nm(&self, sample: u8) -> f64 {
        let across = f64::from(self.plot.w) * f64::from(sample) / f64::from(SAMPLES - 1);
        (across - f64::from(BEHIND)) / self.per_nm
    }

    /// How far ahead the plot reaches.
    fn range_nm(&self) -> f64 {
        self.nm(SAMPLES - 1)
    }

    fn y(&self, ft: f64) -> f32 {
        let part = (ft - self.floor) / (self.top - self.floor);
        self.plot.bottom() - self.plot.h * part as f32
    }

    fn x(&self, nm: f64) -> f32 {
        self.plot.x + BEHIND + (nm * self.per_nm) as f32
    }
}

/// The ground along the track, with the aircraft at its altitude at the left. Only what of
/// it stands in a band has the band's colour.
pub(in super::super) fn draw(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, area: Rect) {
    ui.canvas.fill(area, Theme::BLACK);
    let (edge, area) = area.split_top(1.0);
    ui.canvas.fill(edge, Theme::WHITE);
    let (Some(fix), Some(bands)) = (view.suite.sensed.gps, Bands::of(view.suite)) else {
        return;
    };
    let Some(altitude_ft) = fix.altitude_ft else {
        return;
    };
    let (_, plot) = area.split_left(HEIGHTS);
    let (plot, _) = plot.split_bottom(DISTANCES);
    let [top, foot] = SKY;
    ui.canvas.shade(plot, top, foot);
    let mut scale = Scale::of(plot, altitude_ft, view.state.map.scale_nm());
    let heights: Vec<Option<f64>> = (0..SAMPLES)
        .map(|sample| {
            let at = fix.at.moved(fix.track_deg, scale.nm(sample));
            view.db.terrain_ft(at)
        })
        .collect();
    scale.named_ft = heights.iter().copied().flatten().fold(0.0, f64::min);
    ui.clip(plot, |ui| {
        gaps(ui, &scale, &heights);
        lines(ui, &scale);
        let known = heights.iter().copied().flatten();
        let from = known.fold(scale.floor, f64::max);
        let mut coloured = soil(scale.floor, from);
        coloured.extend(between(&bands.listed(), scale.floor));
        for piece in coloured {
            standing(ui, &scale, &heights, piece);
        }
        for (foot, _) in bands.listed() {
            parted(ui, &scale, &heights, foot);
        }
        let ridge = heights.iter().zip(0_u8..);
        let ridge = ridge.map(|(ft, sample)| {
            let x = scale.x(scale.nm(sample));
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
    aircraft(ui, pt(plot.x + BEHIND, scale.y(altitude_ft)));
}

/// The slices of the ground from the lowest on: from where to where each reaches, and its
/// colour.
fn soil(floor: f64, highest: f64) -> Vec<([f64; 2], Rgba8)> {
    let [top, foot] = SOIL;
    let slices = (0..SHADES).map(|slice| {
        let part = f32::from(slice) / f32::from(SHADES);
        let from = floor + (highest - floor) * f64::from(part);
        (from, Theme::mix(foot, top, part))
    });
    between(&slices.collect::<Vec<_>>(), floor)
}

/// Each of the colours, listed by where they begin, up to where the next one does.
fn between(listed: &[(f64, Rgba8)], floor: f64) -> Vec<([f64; 2], Rgba8)> {
    let ends = listed.iter().skip(1).map(|(from, _)| *from);
    let ends = ends.chain([f64::INFINITY]);
    let pieces = listed.iter().zip(ends);
    let pieces = pieces.map(|((from, colour), to)| ([from.max(floor), to.max(floor)], *colour));
    pieces.collect()
}

/// Where the height of the ground is not known, from the foot of the plot to its top: the
/// ground may reach anywhere.
fn gaps(ui: &mut Ui<'_, '_, Act>, scale: &Scale, heights: &[Option<f64>]) {
    let x = |sample: u8| scale.x(scale.nm(sample));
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

/// What of the ground stands between two heights, in one colour. Where it reaches through
/// both all along it is one piece, as a scene has room for only so many.
fn standing(
    ui: &mut Ui<'_, '_, Act>,
    scale: &Scale,
    heights: &[Option<f64>],
    ([from, to], colour): ([f64; 2], Rgba8),
) {
    let [foot, top] = [from, to.min(scale.top)].map(|ft| scale.y(ft));
    let whole = |ui: &mut Ui<'_, '_, Act>, [left, right]: [f32; 2]| {
        let piece = Rect::new(left, top, right - left, foot - top);
        ui.canvas.fill(piece, colour);
    };
    let mut through: Option<[f32; 2]> = None;
    for (sample, pair) in (0_u8..).zip(heights.windows(2)) {
        let left = scale.x(scale.nm(sample));
        // A little over the next, so that the sky is not seen between them.
        let right = scale.x(scale.nm(sample + 1)) + 0.6;
        let known = match pair {
            [Some(a), Some(b)] if a.max(*b) > from => Some([*a, *b]),
            _ => None,
        };
        if known.is_some_and(|[a, b]| a.min(b) >= to) {
            through = Some([through.map_or(left, |[begun, _]| begun), right]);
            continue;
        }
        if let Some(piece) = through.take() {
            whole(ui, piece);
        }
        let Some(ends) = known else { continue };
        let [a, b] = ends.map(|ft| scale.y(ft.max(from).min(to)));
        let slice = [pt(left, foot), pt(left, a), pt(right, b), pt(right, foot)];
        ui.canvas.polygon(&slice, colour);
    }
    if let Some(piece) = through {
        whole(ui, piece);
    }
}

/// A thin line across the ground where the colour from `from` on begins.
fn parted(ui: &mut Ui<'_, '_, Act>, scale: &Scale, heights: &[Option<f64>], from: f64) {
    let y = scale.y(from);
    for (sample, pair) in (0_u8..).zip(heights.windows(2)) {
        if pair.iter().flatten().filter(|ft| **ft > from).count() == 2 {
            let [left, right] = [sample, sample + 1].map(|sample| scale.x(scale.nm(sample)));
            let line = Rect::new(left, y - 0.5, right - left, 1.0);
            ui.canvas.fill(line, Theme::with_alpha(Theme::BLACK, 90));
        }
    }
}

/// The aircraft: a pointer toward where it goes, its tip at `at`.
fn aircraft(ui: &mut Ui<'_, '_, Act>, at: Point) {
    let body = [
        pt(at.x - 16.0, at.y - 5.0),
        pt(at.x, at.y),
        pt(at.x - 16.0, at.y + 5.0),
    ];
    ui.canvas
        .edged_polygon(&body, Theme::WHITE, 1.0, Theme::BLACK);
}

/// The heights a line stands for.
fn rows(scale: &Scale) -> impl Iterator<Item = f64> {
    let named = (scale.named_ft / scale.grain).floor() * scale.grain;
    let first = ((scale.floor / scale.grain).ceil() * scale.grain).max(named);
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

/// The two axes with a mark at each step and a shorter one between two.
fn axes(ui: &mut Ui<'_, '_, Act>, area: Rect, scale: &Scale) {
    let plot = scale.plot;
    let foot = pt(plot.x, plot.bottom());
    for end in [pt(plot.x, plot.y), pt(plot.right(), plot.bottom())] {
        ui.canvas.line(foot, end, 1.0, Theme::WHITE);
    }
    heights_named(ui, scale);
    distances_named(ui, area.bottom() - 8.0, scale);
}

/// The heights at the left.
fn heights_named(ui: &mut Ui<'_, '_, Act>, scale: &Scale) {
    let plot = scale.plot;
    let named = (scale.named_ft / scale.grain).floor() * scale.grain;
    for height in rows(scale) {
        let half = scale.grain / 2.0;
        for (ft, long) in [(height, 4.0), (height - half, 3.0), (height + half, 3.0)] {
            let y = scale.y(ft);
            if ft >= named && (plot.y..plot.bottom()).contains(&y) {
                ui.canvas
                    .line(pt(plot.x - long, y), pt(plot.x, y), 1.0, Theme::WHITE);
            }
        }
        let y = scale.y(height);
        // A figure that would hang over an end of the axis is left out.
        if (plot.y + 6.0..plot.bottom() - 4.0).contains(&y) {
            let style = bold(PageCaps::SMALL, Theme::WHITE).right();
            let at = pt(plot.x - 9.0, y);
            ui.canvas.text(at, style, &signed(format!("{height:.0}")));
        }
    }
}

/// The distances ahead in whole steps, their figures at `y`.
fn distances_named(ui: &mut Ui<'_, '_, Act>, y: f32, scale: &Scale) {
    let plot = scale.plot;
    let step = [0.1, 0.2, 0.5, 1.0, 2.0, 5.0, 10.0, 20.0, 50.0, 100.0]
        .into_iter()
        .find(|step| scale.range_nm() / step < 7.0)
        .unwrap_or(200.0);
    for half in 0_u8..14 {
        let x = scale.x(f64::from(half) * step / 2.0);
        let long = if half % 2 == 0 { 5.0 } else { 3.0 };
        if x < plot.right() {
            let from = pt(x, plot.bottom());
            ui.canvas
                .line(from, pt(x, from.y + long), 1.0, Theme::WHITE);
        }
    }
    let places = (0_u8..7).map(|index| f64::from(index) * step);
    // The last stands within the page's edge.
    let places = places.filter(|nm| scale.x(*nm) < plot.right() - 16.0);
    let places: Vec<f64> = places.collect();
    let last = places.len().saturating_sub(1);
    let label = bold(PageCaps::SMALL, Theme::WHITE);
    for (index, nm) in places.iter().enumerate() {
        let at = pt(scale.x(*nm), y);
        let digits = usize::from(step < 1.0 && index > 0);
        let number = format!("{nm:.digits$}");
        if index == 0 || index == last {
            forms::measured_within(ui, at, label, 60.0, (&number, "NM"));
        } else {
            ui.canvas.text(at, label, &number);
        }
    }
}
