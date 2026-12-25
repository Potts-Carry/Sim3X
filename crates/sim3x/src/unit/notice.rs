//! What the display says over whatever it shows: of its own doing, and of the flight.

use sim_glass::{GlassError, LayerId, PageCaps, Rect, Rgba8, Theme, Ui, UnitFrame, pt};

use sim3x_avionics::Suite;

use super::act::{Act, Popup};
use super::data_bar;
use super::painter::{Painter, SCREEN};
use super::style::bold;
use super::{DisplayUnit, View};

/// How long it says so, seconds.
const SHOWN_S: f64 = 3.0;
/// How long a message about the flight stands over the page, seconds.
const ADVISED_S: f64 = 10.0;
/// The plate of a message about the flight: at its top, where its upper half ends, and its
/// lower half.
const PLATE: [Rgba8; 3] = [
    Rgba8::rgb(248, 250, 247),
    Rgba8::rgb(210, 220, 219),
    Rgba8::rgb(168, 178, 179),
];
const PLATE_EDGE: Rgba8 = Rgba8::rgb(118, 128, 130);
/// Height of that plate and the radius of its corners, pixels.
const PLATE_PX: f32 = 57.0;
const CORNER_PX: f32 = 12.0;
/// How far its middle stands above the bar of the page, whose upper half it covers.
const ABOVE_BAR_PX: f32 = 11.0;
/// What it takes of the foot of the whole screen, with the time beneath it left free.
pub(super) const ADVISED_PX: f32 = PLATE_PX + 12.0;
/// Its greatest width there: beside the compass.
const BESIDE_PX: f32 = 456.0;

/// Whether a picture of the screen was saved.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Saved {
    /// None was, or it has been said for long enough.
    Not,
    /// Since the last frame.
    Just,
    /// It is being said since then, seconds on the display's clock.
    Since(f64),
}

/// Says over `frame` that a picture of the screen was saved, for a while after it was. The
/// touches go to what lies beneath.
pub(super) fn draw(
    unit: &mut DisplayUnit,
    frame: UnitFrame,
    now_s: f64,
) -> Result<UnitFrame, GlassError> {
    let since = match unit.saved {
        Saved::Not => return Ok(frame),
        Saved::Just => now_s,
        Saved::Since(since) => since,
    };
    if now_s - since >= SHOWN_S {
        unit.saved = Saved::Not;
        return Ok(frame);
    }
    unit.saved = Saved::Since(since);
    let mut p = Painter::over(&mut unit.buffers, frame);
    p.scene(|ui| {
        let y = SCREEN.bottom() - data_bar::STATUS_H - 40.0;
        let plate = Rect::centred(pt(SCREEN.centre().x, y), 330.0, 48.0);
        ui.canvas.layer(LayerId::Annunciation);
        let edge = Some((2.0, Theme::EDGE));
        ui.canvas.rounded(plate, 8.0, Some(Theme::WINDOW), edge);
        let style = bold(PageCaps::TITLE, Theme::WHITE);
        ui.canvas
            .text(plate.centre(), style, "Screenshot saved to card");
    })?;
    Ok(p.frame)
}

/// The newest message about the flight, and since when the crew has it before them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Advised {
    /// When it came, on the clock of the avionics.
    at_s: f64,
    /// Since when no window hid it, on the clock of the display.
    since_s: Option<f64>,
}

impl Advised {
    /// Goes on from `before` to what is to be read now. One that comes while a window is
    /// open waits until it is closed.
    pub(super) fn follow(
        before: Option<Self>,
        suite: &Suite,
        window: bool,
        now_s: f64,
    ) -> Option<Self> {
        let at_s = suite.alerts.advice()?.at_s;
        let since_s = before
            .filter(|advised| advised.at_s == at_s)
            .and_then(|advised| advised.since_s)
            .or_else(|| (!window).then_some(now_s));
        Some(Self { at_s, since_s })
    }

    fn is_due(self, now_s: f64) -> bool {
        self.since_s.is_some_and(|since| now_s - since < ADVISED_S)
    }
}

/// Lays the newest message about the flight over the foot of `area` while no window is
/// open. Touching it opens the messages.
pub(super) fn advise(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, area: Rect) {
    let state = view.state;
    let due = state.advised.is_some_and(|told| told.is_due(view.now_s));
    let advice = view.suite.alerts.advice();
    let Some(message) = advice.filter(|_| due && state.popups.is_empty()) else {
        return;
    };
    let style = bold(PageCaps::ROW, Theme::BLACK);
    let widest = if state.split {
        area.w - 24.0
    } else {
        BESIDE_PX
    };
    let wide = ui.canvas.width(style, &message.text) + 40.0;
    let wide = wide.clamp(180.0, widest);
    let at = if state.split {
        pt(area.centre().x, area.bottom() - ABOVE_BAR_PX)
    } else {
        let foot = area.bottom() - 8.0;
        pt(area.right() - wide / 2.0 - 12.0, foot - PLATE_PX / 2.0)
    };
    let plate = Rect::centred(at, wide, PLATE_PX);
    ui.canvas.layer(LayerId::Annunciation);
    glossy(ui, plate);
    ui.canvas
        .text_fitted(plate.centre(), style, plate.w - 16.0, &message.text);
    // The names in the bar can be touched past the plate.
    let free = Rect::new(plate.x, plate.y, plate.w, area.bottom() - plate.y);
    ui.hit(
        if state.split { free } else { plate },
        Act::Open(Popup::Messages),
    );
}

/// A plate that shines in its upper half.
fn glossy(ui: &mut Ui<'_, '_, Act>, plate: Rect) {
    let [top, middle, foot] = PLATE;
    ui.canvas.rounded(plate, CORNER_PX, Some(foot), None);
    let (upper, _) = plate.split_top(PLATE_PX / 2.0);
    ui.canvas.clipped(upper, |canvas| {
        canvas.rounded(plate, CORNER_PX, Some(top), None);
        let (_, shaded) = upper.split_top(CORNER_PX);
        canvas.shade(shaded, top, middle);
    });
    let edge = Some((3.0, PLATE_EDGE));
    ui.canvas.rounded(plate, CORNER_PX, None, edge);
}
