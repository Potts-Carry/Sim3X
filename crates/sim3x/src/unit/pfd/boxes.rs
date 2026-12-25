//! The readouts round the compass: wind, minimums and crew alerts.

use sim_glass::{Align, FlightCaps, GroupId, LayerId, Rect, Theme, Ui, polar, pt};

use sim3x_avionics::suite::alerts::AlertLevel;
use sim3x_avionics::suite::settings::WindView;

use super::super::act::{Act, Entry, Popup, Tool};
use super::super::style::{PLATE, compass, flash, flight};
use super::left_out::LeftOut;
use super::{Scene, plates};
use sim3x_avionics::command::{AlertCommand, Command};

/// Crew alerts shown at once.
const ALERTS_SHOWN: usize = 7;
/// Height of a crew alert's line.
const ALERT_PX: f32 = 19.0;
/// Height of the mark that there are more.
const MORE_PX: f32 = 16.0;

pub(super) fn draw(ui: &mut Ui<'_, '_, Act>, scene: &Scene<'_>) {
    ui.canvas.layer(LayerId::Annunciation);
    wind(ui, scene);
    minimums(ui, scene);
}

fn wind(ui: &mut Ui<'_, '_, Act>, scene: &Scene<'_>) {
    let suite = scene.suite;
    let view = suite.settings.pfd.wind;
    if view == WindView::Off {
        return;
    }
    let centre = scene.at.compass;
    let plate = Rect::new(centre.x - 249.0, centre.y - 132.5, 92.0, 51.0);
    ui.canvas
        .rounded(plate, 7.0, Some(PLATE), Some((1.5, Theme::EDGE)));
    let heading = suite.sensed.attitude.and_then(|a| a.heading_deg);
    let (Some(wind), Some(heading)) = (suite.flight.wind, heading) else {
        ui.lines(
            plate,
            "NO WIND\nDATA",
            flight(FlightCaps::LABEL, Theme::WHITE),
        );
        return;
    };
    let heading_true = heading + suite.flight.variation_deg;
    let white = flight(FlightCaps::MARK, Theme::WHITE).of(GroupId::Wind);
    let unit = flight(FlightCaps::FINE, Theme::WHITE);
    let right = plate.right() - 6.0;
    let (upper, lower) = (plate.y + 15.5, plate.y + 36.5);
    match view {
        WindView::Components => {
            let head = wind.head_kt(heading_true);
            let cross = wind.from_right_kt(heading_true);
            // The two arrows cross where the wind would meet the aircraft.
            let meet = pt(plate.x + 20.0, plate.y + 20.0);
            let (down, across) = (head >= 0.0, cross >= 0.0);
            arrow(ui, meet, if down { 180.0 } else { 0.0 });
            arrow(ui, meet, if across { 270.0 } else { 90.0 });
            for (y, kt) in [(upper, cross), (lower, head)] {
                let text = format!("{:.0}", kt.abs());
                ui.canvas
                    .runs(pt(right, y), Align::Right, &[(white, &text), (unit, "KT")]);
            }
        }
        _ => {
            let from = wind.from_deg() - suite.flight.variation_deg;
            arrow(
                ui,
                pt(plate.x + 20.0, plate.centre().y),
                (wind.from_deg() + 180.0 - heading_true) as f32,
            );
            let speed = format!("{:.0}", wind.speed_kt());
            let from = format!("{}°", compass(from));
            ui.canvas.runs(
                pt(right, upper),
                Align::Right,
                &[(white, &speed), (unit, "KT")],
            );
            ui.canvas.runs(
                pt(right, lower),
                Align::Right,
                &[(white, &from), (unit, "M")],
            );
        }
    }
}

/// An arrow pointing `deg` clockwise from up.
fn arrow(ui: &mut Ui<'_, '_, Act>, at: sim_glass::Point, deg: f32) {
    let angle = deg.to_radians();
    let tip = polar(at, 14.0, angle);
    let tail = polar(at, -14.0, angle);
    ui.canvas.line(tail, tip, 2.0, Theme::WHITE);
    let head = [
        tip,
        polar(tip, 11.0, angle + 2.7),
        polar(tip, 11.0, angle - 2.7),
    ];
    ui.canvas.polygon(&head, Theme::WHITE);
}

fn minimums(ui: &mut Ui<'_, '_, Act>, scene: &Scene<'_>) {
    let suite = scene.suite;
    // Where round gauges leave little room, only a set value has its box.
    let crowded = suite.settings.pfd.round_gauges && scene.at.wide;
    if crowded && suite.selections.minimums_ft.is_none() {
        return;
    }
    let centre = scene.at.compass;
    let plate = Rect::new(centre.x + 157.0, centre.y - 132.5, 92.0, 51.0);
    ui.canvas
        .rounded(plate, 7.0, Some(PLATE), Some((1.5, Theme::EDGE)));
    ui.hit(plate, Act::Enter(Entry::Minimums));
    let colour = super::altitude::minimums_colour(suite);
    ui.canvas.text(
        pt(plate.centre().x, plate.y + 15.0),
        flight(FlightCaps::LABEL, Theme::WHITE),
        "BARO MIN",
    );
    let value = flight(FlightCaps::MARK, colour);
    let minimums = suite.selections.minimums_ft;
    let minimums = minimums.map(|ft| format!("{ft:.0}"));
    let shown = minimums.as_deref().map_or((value, "____"), |text| {
        (value.of(GroupId::Selections), text)
    });
    let at = pt(plate.right() - 12.0, plate.y + 36.5);
    let runs = [shown, (flight(FlightCaps::FINE, colour), "FT")];
    ui.canvas.runs(at, Align::Right, &runs);
}

/// How many lines of alerts there is room for from `top` down: in the narrow pane what the
/// standby instrument contradicts stands beneath them.
fn lines_above_the_comparison(scene: &Scene<'_>, top: f32) -> usize {
    let beneath = plates::comparator_window(scene.suite, &scene.at).filter(|_| !scene.at.wide);
    let Some(beneath) = beneath else {
        return ALERTS_SHOWN;
    };
    let room = beneath.y - 4.0 - top - 10.0 - MORE_PX;
    ((room / ALERT_PX).max(1.0) as usize).min(ALERTS_SHOWN)
}

/// The crew alerts, right of the compass, the most serious first. Returns those there is no
/// room for.
pub(super) fn alerts(ui: &mut Ui<'_, '_, Act>, scene: &Scene<'_>) -> LeftOut {
    let alerts = &scene.suite.alerts.crew;
    if alerts.is_empty() {
        return LeftOut::default();
    }
    let centre = scene.at.compass;
    let top = centre.y - 78.0;
    let room = lines_above_the_comparison(scene, top);
    // A mark under the last line says that there are more.
    let more = alerts.len() > room;
    let shown = alerts.len().min(room);
    let foot_px = if more { MORE_PX } else { 0.0 };
    let height = shown as f32 * ALERT_PX + 10.0 + foot_px;
    let window = Rect::new(centre.x + 146.0, top, 128.0, height);
    ui.canvas
        .rounded(window, 5.0, Some(Theme::BLACK), Some((2.0, Theme::EDGE)));
    let seen = Act::Send(Command::Alert(AlertCommand::Acknowledge));
    if more {
        let every = Act::Open(Popup::Tool(Tool::CrewAlerts));
        ui.hit(window, Act::All(vec![seen, every]));
        let foot = pt(window.centre().x, window.bottom() - 6.0);
        let down = [
            foot,
            pt(foot.x - 10.0, foot.y - 13.0),
            pt(foot.x + 10.0, foot.y - 13.0),
        ];
        ui.canvas.polygon(&down, Theme::YELLOW);
    } else {
        ui.hit(window, seen);
    }
    for (index, alert) in alerts.iter().take(shown).enumerate() {
        let y = window.y + 5.0 + (index as f32 + 0.5) * ALERT_PX;
        let (colour, urgent) = match alert.level {
            AlertLevel::Warning => (Theme::RED, true),
            AlertLevel::Caution => (Theme::YELLOW, false),
            AlertLevel::Advisory => (Theme::WHITE, false),
        };
        if !urgent || alert.acknowledged || flash(scene.now_s * 2.0) {
            let style = flight(FlightCaps::MARK, colour).left();
            ui.canvas.text(pt(window.x + 8.0, y), style, &alert.text);
        }
    }
    LeftOut::of(alerts.iter().skip(shown).map(|alert| alert.level))
}
