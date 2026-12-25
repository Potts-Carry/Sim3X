//! The databases aboard: what the crew acknowledges of them as power comes on, and the page
//! that tells all of them.

mod signs;
mod updates;

use sim_glass::{Align, PageCaps, Rect, Theme, Ui, pt};

use sim3x_avionics::navdata::Edition;

use super::super::View;
use super::super::act::{Act, ListId};
use super::super::forms;
use super::super::style::bold;

pub(super) use updates::draw as updates;

const WEATHER: &str = "CAUTION - ADVISORY ONLY\n\
    Datalink weather information is subject to service interruptions, may contain errors or \
    inaccuracies, and should not be relied upon exclusively. You are urged to check \
    alternate weather information sources prior to making safety related decisions.\n\
    \n\
    You acknowledge and agree that you shall be solely responsible for use of weather \
    information and all decisions taken with respect thereto.";
const TERRAIN: &str = "All map and terrain data provided is only to be used as a general \
    reference to your surrounding and as an aid to situational awareness.";
/// Height of a line of what is to be acknowledged.
const LINE: f32 = 16.0;
/// Height of a line of the page.
const LINE_H: f32 = 20.0;
/// How far the lines are from the sides of the page.
const ASIDE: f32 = 10.0;

/// Draws the databases, and beneath them what the crew acknowledges.
pub(crate) fn draw(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, area: Rect) {
    let terrain = forms::wrapped(
        ui,
        bold(PageCaps::SMALL, Theme::YELLOW),
        area.w - 24.0,
        TERRAIN,
    );
    let weather = forms::wrapped(
        ui,
        bold(PageCaps::SMALL, Theme::WHITE),
        area.w - 24.0,
        WEATHER,
    );
    let tall = |lines: &[String]| lines.len() as f32 * LINE + 12.0;
    let (rest, foot) = area.split_bottom(tall(&terrain));
    let (rows, middle) = rest.split_bottom(tall(&weather));
    editions(ui, view, rows);
    for (place, lines, colour) in [
        (middle, weather, Theme::WHITE),
        (foot, terrain, Theme::YELLOW),
    ] {
        let ends = [pt(place.x, place.y), pt(place.right(), place.y)];
        ui.canvas.path(&ends, 1.5, Theme::EDGE);
        for (index, line) in lines.iter().enumerate() {
            let at = pt(
                place.centre().x,
                place.y + 6.0 + (index as f32 + 0.5) * LINE,
            );
            ui.canvas.text(at, bold(PageCaps::SMALL, colour), line);
        }
    }
}

/// What is said of an edition nobody can tell the age of.
const UNDATED: &str = "Date unknown";

/// Whether `edition` is not to be relied on: its last day has passed or is not known, or
/// nobody has renewed what is aboard.
fn is_late(view: &View<'_>, edition: &Edition) -> bool {
    let sensed = &view.suite.sensed;
    // Terrain stays good.
    let old = sensed.databases_expired && !edition.expires.is_empty();
    old || edition.is_undated() || sensed.utc_s.is_some_and(|utc| edition.expired(utc))
}

/// A line of the page: its words, those that follow in yellow, and whether it is a heading.
#[derive(Debug, Default)]
struct Line {
    words: String,
    late: String,
    heading: bool,
}

impl Line {
    fn of(words: String) -> Self {
        Self {
            words,
            ..Self::default()
        }
    }
}

/// Every database with its cycle and its days, and what the display says of itself.
pub(crate) fn information(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, area: Rect) {
    let mut lines = Vec::new();
    let editions = view.db.editions();
    for edition in &editions {
        lines.extend(told(view, edition));
        lines.push(Line::default());
    }
    if editions.is_empty() {
        lines.push(Line::of("No databases found".to_owned()));
    }
    lines.push(Line {
        heading: true,
        ..Line::of("Other System Information".to_owned())
    });
    let version = env!("CARGO_PKG_VERSION");
    let number = system_id(&view.suite.aircraft.registration);
    for words in [
        format!("System Software Version {version}"),
        format!("System ID: {number}"),
        "Unit ID: 0000000001".to_owned(),
    ] {
        lines.extend([Line::default(), Line::of(words)]);
    }
    let area = Rect::new(area.x + ASIDE, area.y, area.w - 2.0 * ASIDE, area.h);
    let place = (ListId::Popup, area, LINE_H);
    forms::list(ui, view.state, place, lines.len(), |ui, index, cell| {
        let Some(line) = lines.get(index) else {
            return;
        };
        let middle = cell.centre();
        if line.heading {
            let style = bold(PageCaps::LABEL, Theme::CYAN);
            let half = ui.canvas.width(style, &line.words) / 2.0;
            ui.canvas.text(middle, style, &line.words);
            let under = [-half, half].map(|x| pt(middle.x + x, middle.y + 8.0));
            ui.canvas.path(&under, 1.0, Theme::CYAN);
            return;
        }
        let runs = [
            (bold(PageCaps::LABEL, Theme::WHITE), line.words.as_str()),
            (bold(PageCaps::LABEL, Theme::YELLOW), line.late.as_str()),
        ];
        ui.canvas.runs(pt(cell.x, middle.y), Align::Left, &runs);
    });
}

/// What the page says of `edition`: the day it ends in yellow once it is out of date, and in
/// yellow too that this day is not known.
fn told(view: &View<'_>, edition: &Edition) -> Vec<Line> {
    let Edition {
        coverage,
        cycle,
        effective,
        expires,
        ..
    } = edition;
    let name = match cycle.as_str() {
        "" => coverage.clone(),
        cycle => format!("{coverage} Cycle {cycle}"),
    };
    let dated = match (effective.as_str(), expires.as_str()) {
        _ if edition.is_undated() => Some(Line {
            late: UNDATED.to_owned(),
            ..Line::default()
        }),
        (_, "") => None,
        (from, until) if is_late(view, edition) => Some(Line {
            late: until.to_owned(),
            ..Line::of(format!("Effective {from} to "))
        }),
        (from, until) => Some(Line::of(format!("Effective {from} to {until}"))),
    };
    core::iter::once(Line::of(name)).chain(dated).collect()
}

/// The number the display of an aircraft is known by, always the same for the same aircraft.
fn system_id(registration: &str) -> String {
    let mixed = registration.bytes().fold(2_166_136_261_u32, |mixed, byte| {
        (mixed ^ u32::from(byte)).wrapping_mul(16_777_619)
    });
    format!("60002{:08}", mixed % 100_000_000)
}

/// A row for each edition, all of it yellow once it is out of date.
fn editions(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, area: Rect) {
    let editions = view.db.editions();
    if editions.is_empty() {
        forms::nothing(ui, area, "No databases found");
        return;
    }
    let row = (area.h / editions.len() as f32).min(34.0);
    for (index, edition) in editions.iter().enumerate() {
        let y = area.y + (index as f32 + 0.5) * row;
        let utc = view.suite.sensed.utc_s;
        let passed = utc.is_some_and(|utc| edition.expired(utc));
        let late = is_late(view, edition);
        let colour = if late { Theme::YELLOW } else { Theme::WHITE };
        signs::draw(ui.canvas, pt(area.x + 20.0, y), edition.holds);
        let name = format!("{} {}", edition.coverage, edition.cycle);
        let style = bold(PageCaps::LABEL, colour);
        let at = pt(area.x + 40.0, y);
        ui.canvas
            .text_fitted(at, style.left(), area.w * 0.5, name.trim_end());
        let dated = match edition.expires.as_str() {
            _ if edition.is_undated() => UNDATED.to_owned(),
            "" => continue,
            expires if passed => format!("Expired {expires}"),
            // What it says of itself is not so.
            _ if late => "Expired".to_owned(),
            expires => format!("Expires {expires}"),
        };
        ui.canvas
            .runs(pt(area.right() - 8.0, y), Align::Right, &[(style, &dated)]);
    }
}
