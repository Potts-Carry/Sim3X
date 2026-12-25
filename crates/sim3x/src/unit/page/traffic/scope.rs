//! Rings round the aircraft with the traffic in them, the nose up.

use sim_glass::{Canvas, PageCaps, Point, Rect, Rgba8, Theme, Ui, polar, pt};

use sim3x_avionics::Suite;
use sim3x_avionics::suite::hazards::{Threat, TrafficTrack};

use super::super::super::act::Act;
use super::super::super::forms::measured;
use super::super::super::state::look_ahead_s;
use super::super::super::style::bold;
use super::super::super::symbols;
use super::super::chart_frame::scale_text;
use super::symbol::{self, Mark, Vector};

/// Up to this outer ring a scope stands in a small window, pixels.
const SMALL_PX: f32 = 90.0;
/// From this outer ring on there is room beside it for what it stands for, pixels.
const LARGE_PX: f32 = 200.0;
/// Half the span of the aircraft in the middle of a large scope, pixels.
const OWN_PX: f32 = 21.0;
/// From one dash of a ring to the next, pixels.
const DASH_PX: f32 = 8.4;
/// The line the dashes lie on.
const FAINT: Rgba8 = Rgba8::rgb(75, 78, 80);
/// The marks between the quarters of the outer ring.
const MARKS: Rgba8 = Rgba8::rgb(166, 170, 172);

/// A scope and what is told of the traffic in it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Scope<'a> {
    pub(crate) centre: Point,
    /// Of the outer ring, pixels.
    pub(crate) radius: f32,
    /// The rings, nautical miles, the outer one last.
    pub(crate) rings_nm: &'a [f64],
    /// Every aircraft is named.
    pub(crate) idents: bool,
    /// The vectors show how traffic moves seen from the aircraft.
    pub(crate) relative: bool,
    /// Name of the aircraft that is picked out: the others are told less of.
    pub(crate) chosen: Option<&'a str>,
    /// The rings are drawn, with their marks and names. The window of an alert draws its own.
    pub(crate) ringed: bool,
}

/// A ring of dashes of equal length, however large it is.
pub(in super::super) fn dashed_ring(c: &mut Canvas<'_>, centre: Point, radius: f32) {
    let dashes = (std::f32::consts::TAU * radius / DASH_PX).round().max(8.0);
    let turn = std::f32::consts::TAU / dashes;
    for dash in 0..dashes as u32 {
        let from = (dash as f32 - 0.25) * turn;
        c.arc(centre, radius, [from, turn * 0.5], 1.3, Theme::WHITE);
    }
}

/// The same on a line that is hardly seen.
fn lined_ring(c: &mut Canvas<'_>, centre: Point, radius: f32) {
    c.arc(centre, radius, [0.0, std::f32::consts::TAU], 2.0, FAINT);
    dashed_ring(c, centre, radius);
}

/// Where the nose points, true degrees, and whether that is the heading and not the track.
pub(in super::super) fn nose(suite: &Suite) -> Option<(f64, bool)> {
    let fix = suite.sensed.gps?;
    let heading = suite.sensed.attitude.and_then(|a| a.heading_deg);
    Some(heading.map_or((fix.track_deg, false), |deg| {
        (deg + suite.flight.variation_deg, true)
    }))
}

impl Scope<'_> {
    fn range_nm(&self) -> f64 {
        self.rings_nm.last().copied().unwrap_or(1.0)
    }

    /// The place on the screen of a place seen `north` and `east` of the aircraft.
    fn place(&self, [north, east]: [f64; 2], nose_deg: f64) -> Point {
        let angle = east.atan2(north) - nose_deg.to_radians();
        let far = (north.hypot(east) / self.range_nm()) as f32 * self.radius;
        polar(self.centre, far, angle as f32)
    }

    /// Draws the rings and the traffic, and gives where each aircraft stands. Without a
    /// position of its own nothing heard has a place, and empty rings would say that nobody
    /// is near.
    pub(crate) fn draw<'s>(
        &self,
        ui: &mut Ui<'_, '_, Act>,
        suite: &'s Suite,
    ) -> Vec<(&'s TrafficTrack, Point)> {
        let [title, words] = if self.radius > SMALL_PX {
            [PageCaps::TITLE, PageCaps::LABEL]
        } else {
            [PageCaps::LABEL, PageCaps::SMALL]
        };
        let Some((nose_deg, _)) = nose(suite) else {
            let style = bold(title, Theme::YELLOW);
            ui.canvas.text(self.centre, style, "No Position");
            return Vec::new();
        };
        for ring in self.rings_nm.iter().filter(|_| self.ringed) {
            self.ring(ui, *ring);
        }
        let c = &mut *ui.canvas;
        let least = if self.ringed { 14.0 } else { OWN_PX };
        let own = (self.radius * 0.1).clamp(least, OWN_PX);
        symbols::ownship(c, self.centre, 0.0, own);
        let mut placed: Vec<(&TrafficTrack, Point)> = Vec::new();
        for track in &suite.hazards.traffic {
            let outside = track.distance_nm > self.range_nm();
            // Only a threat past the edge is told of, by its direction.
            if outside && track.threat != Threat::Alert {
                continue;
            }
            let toward = (track.bearing_deg - nose_deg).to_radians() as f32;
            let off_scale = outside.then_some(toward);
            let at = if outside {
                polar(self.centre, self.radius, toward)
            } else {
                self.place(track.place_nm(), nose_deg)
            };
            symbol::draw(c, at, &self.mark(track, nose_deg, off_scale));
            placed.push((track, at));
        }
        if placed
            .iter()
            .any(|(track, _)| track.distance_nm > self.range_nm())
        {
            let at = pt(self.centre.x, self.centre.y + self.radius * 0.64);
            c.text(at, bold(words, Theme::YELLOW), "TA OFF SCALE");
        }
        placed
    }

    fn mark<'t>(&self, track: &'t TrafficTrack, nose_deg: f64, off_scale: Option<f32>) -> Mark<'t> {
        let chosen = self.chosen == Some(track.traffic.ident.as_str());
        let told = chosen || self.chosen.is_none() || track.threat == Threat::Alert;
        let vector = if self.relative {
            let ends = track.place_in_nm(look_ahead_s(self.range_nm()));
            ends.map(|end| Vector::Relative(self.place(end, nose_deg)))
        } else {
            told.then_some(Vector::Absolute)
        };
        let turned = track.traffic.track_deg;
        Mark {
            track,
            back: !told,
            turned_rad: turned.map(|deg| (deg - nose_deg).to_radians() as f32),
            vector: vector.filter(|_| off_scale.is_none()),
            label: told,
            ident: chosen || (self.idents && told),
            chosen,
            off_scale,
            small: self.radius <= SMALL_PX,
        }
    }

    fn ring(&self, ui: &mut Ui<'_, '_, Act>, nm: f64) {
        let c = &mut *ui.canvas;
        let ring = self.radius * (nm / self.range_nm()) as f32;
        lined_ring(c, self.centre, ring);
        for hour in 0..12_u8 {
            let at = polar(
                self.centre,
                ring,
                f32::from(hour) * std::f32::consts::FRAC_PI_6,
            );
            if hour % 3 == 0 {
                let side = if self.radius > SMALL_PX { 7.0 } else { 5.0 };
                c.fill(Rect::centred(at, side, side), Theme::WHITE);
            } else if ring == self.radius {
                c.fill(Rect::centred(at, 5.0, 5.0), MARKS);
            }
        }
        // In a small window the rings are a mile apart and need no names.
        if self.radius > SMALL_PX {
            let on = polar(self.centre, ring, std::f32::consts::FRAC_PI_4);
            let (number, unit) = scale_text(nm);
            let style = bold(PageCaps::LABEL, Theme::WHITE);
            let wide = ui.canvas.width(style, &number) + 18.0;
            let plate = if ring == self.radius && ring > LARGE_PX {
                let corner = pt(on.x + 18.5, on.y - 18.5);
                ui.canvas.line(on, corner, 1.0, Theme::EDGE);
                Rect::new(corner.x, corner.y - 19.0, wide, 19.0)
            } else {
                Rect::centred(on, wide, 19.0)
            };
            ui.canvas.fill(plate, Theme::BLACK);
            ui.canvas.frame(plate, 1.0, Theme::EDGE);
            let right = pt(plate.right() - 3.5, plate.centre().y);
            measured(ui, right, style, (&number, unit));
        }
    }
}
