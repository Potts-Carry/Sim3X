//! What a directory says of an airport.

use sim_glass::{Align, Canvas, PageCaps, Point, Rect, Rgba8, Theme, Ui, pt};

use sim3x_avionics::navdata::{AirportService, DirectoryEntry, NavPoint};

use super::super::super::View;
use super::super::super::act::{Act, ListId};
use super::super::super::forms;
use super::super::super::style::bold;

/// Height of the name and the signs under it.
const HEAD_H: f32 = 81.5;
const LINE_H: f32 = 20.0;

/// A line of the page: words of a heading, and words of what stands under it.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
struct Line {
    heading: String,
    words: String,
}

/// The airport's entry, which scrolls under its name in `panel`.
pub(super) fn draw(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, panel: Rect, point: &NavPoint) {
    let detail = view.cache.detail(&point.ident);
    let Some(entry) = detail.and_then(|detail| detail.directory.as_ref()) else {
        forms::nothing(ui, panel, "No Directory Information");
        return;
    };
    let wide = panel.w - 10.0;
    let head = panel.part([6.0, 0.0], [wide, HEAD_H]);
    let rest = panel.part([6.0, HEAD_H], [wide, panel.h - HEAD_H - 4.0]);
    let title = format!("{} ({})", entry.name, point.ident);
    let style = bold(PageCaps::TITLE, Theme::WHITE).left();
    ui.canvas
        .text_fitted(pt(head.x, head.y + 16.5), style, head.w, &title);
    for (place, service) in (0_u8..).zip(&entry.services) {
        let at = pt(head.x + 11.0 + f32::from(place) * 27.0, head.y + 46.5);
        sign(ui.canvas, at, *service);
    }
    // The bar that shows how far the list is stands at its right.
    let lines = lines(ui, entry, rest.w - 14.0);
    let place = (ListId::Page, rest, LINE_H);
    forms::list(ui, view.state, place, lines.len(), |ui, index, cell| {
        if let Some(line) = lines.get(index) {
            let at = pt(cell.x, cell.centre().y);
            let runs = [
                (bold(PageCaps::LABEL, Theme::CYAN), line.heading.as_str()),
                (bold(PageCaps::LABEL, Theme::WHITE), line.words.as_str()),
            ];
            ui.canvas.runs(at, Align::Left, &runs);
        }
    });
}

/// The entry broken into lines no wider than `wide`, an empty one between two matters.
fn lines(ui: &mut Ui<'_, '_, Act>, entry: &DirectoryEntry, wide: f32) -> Vec<Line> {
    let mut lines = Vec::new();
    let mut before = None;
    for (heading, text) in &entry.facts {
        // The hours stand together, as they are one matter.
        let is_hours = heading.ends_with("Hours");
        if before
            .replace(is_hours)
            .is_some_and(|other| !(other && is_hours))
        {
            lines.push(Line::default());
        }
        let mut line = Line {
            heading: format!("{heading}: "),
            words: String::new(),
        };
        let style = bold(PageCaps::LABEL, Theme::WHITE);
        let several = text.lines().nth(1).is_some();
        for paragraph in text.lines() {
            // What has several lines starts beneath its heading.
            if several || !line.words.is_empty() {
                lines.push(std::mem::take(&mut line));
            }
            for word in paragraph.split_whitespace() {
                let longer = if line.words.is_empty() {
                    word.to_owned()
                } else {
                    format!("{} {word}", line.words)
                };
                let taken = ui.canvas.width(style, &line.heading);
                if taken + ui.canvas.width(style, &longer) > wide && !line.words.is_empty() {
                    lines.push(std::mem::take(&mut line));
                    word.clone_into(&mut line.words);
                } else {
                    line.words = longer;
                }
            }
        }
        lines.push(line);
    }
    lines
}

/// The sign of a service.
fn sign(c: &mut Canvas<'_>, at: Point, service: AirportService) {
    const TEAL: Rgba8 = Rgba8::rgb(70, 160, 176);
    const PUMP: Rgba8 = Rgba8::rgb(140, 196, 236);
    const CAR: Rgba8 = Rgba8::rgb(56, 120, 224);
    c.placed(at, 0.0, |c| match service {
        AirportService::Restaurant => {
            c.rounded(
                Rect::centred(pt(0.0, 0.0), 20.0, 20.0),
                3.0,
                Some(TEAL),
                None,
            );
            for x in [-6.0, -4.0, -2.0] {
                c.line(pt(x, -7.0), pt(x, -2.0), 1.2, Theme::WHITE);
            }
            c.line(pt(-4.0, -2.0), pt(-4.0, 7.0), 2.0, Theme::WHITE);
            let blade = [pt(3.0, -7.0), pt(6.0, -5.0), pt(6.0, 1.0), pt(3.0, 1.0)];
            c.polygon(&blade, Theme::WHITE);
            c.line(pt(4.0, 0.0), pt(4.0, 7.0), 2.0, Theme::WHITE);
        }
        AirportService::SelfServeFuel => {
            c.rounded(
                Rect::centred(pt(-2.0, 0.0), 11.0, 18.0),
                1.5,
                Some(PUMP),
                None,
            );
            c.fill(Rect::centred(pt(-2.0, -4.5), 7.0, 5.0), Theme::BLACK);
            let hose = [pt(3.5, 4.0), pt(7.0, 4.0), pt(7.0, -4.0), pt(4.5, -7.0)];
            c.path(&hose, 1.6, PUMP);
            c.line(pt(-9.0, 9.0), pt(5.0, 9.0), 2.0, PUMP);
        }
        AirportService::CourtesyCar => {
            let cabin = [pt(-6.0, -1.0), pt(-3.0, -6.0), pt(4.0, -6.0), pt(7.0, -1.0)];
            c.polygon(&cabin, CAR);
            c.rounded(Rect::centred(pt(0.0, 1.5), 21.0, 6.0), 2.0, Some(CAR), None);
            for x in [-6.0, 6.0] {
                c.disc(pt(x, 5.0), 3.0, Theme::WHITE);
                c.disc(pt(x, 5.0), 1.6, Theme::BLACK);
            }
        }
    });
}
