//! The altitude tape, with the selected altitude above it and the altimeter setting
//! below.

use sim_glass::{Align, FlightCaps, GroupId, LayerId, Rect, Rgba8, Theme, Ui, pt};

use sim3x_avionics::Suite;
use sim3x_avionics::suite::alerts::MinimumsStage;
use sim3x_avionics::suite::selections::STANDARD_INHG;

use super::super::act::{Act, Entry};
use super::super::drum::{self, Window};
use super::super::style::{PLATE_EDGE, TAPE, flash, flight};
use super::Scene;
use super::airspeed::{failed, lit};

/// Pixels a foot takes: the tape shows four hundred.
const PX_PER_FT: f32 = 0.695;
/// What stands in the window of the selected altitude until one is selected.
pub(super) const NONE_YET: &str = "_____";
/// Hectopascals in an inch of mercury.
pub(crate) const HPA_PER_INHG: f64 = 33.863_9;

pub(super) fn draw(ui: &mut Ui<'_, '_, Act>, scene: &Scene<'_>) {
    let tape = scene.at.altitude;
    ui.canvas.layer(LayerId::Tapes);
    ui.canvas.fill(tape, TAPE);
    selected(ui, scene);
    setting(ui, scene);
    let suite = scene.suite;
    let Some(altitude) = suite.flight.altitude_ft else {
        failed(ui, tape, "ALTITUDE\nFAIL");
        return;
    };
    let middle = scene.at.centre.y;
    let y = |ft: f64| middle - (ft - altitude) as f32 * PX_PER_FT;
    ui.canvas.clipped(tape, |c| {
        let first = ((altitude - 260.0) / 20.0).floor() * 20.0;
        for step in 0..28_u8 {
            let ft = first + f64::from(step) * 20.0;
            let at = y(ft);
            let hundred = (ft / 100.0 - (ft / 100.0).round()).abs() < 0.01;
            let long = if hundred { 12.0 } else { 7.0 };
            c.line(pt(tape.x, at), pt(tape.x + long, at), 1.5, Theme::WHITE);
            if !hundred {
                continue;
            }
            let [front, back] = figures(ft);
            // Every fifth figure stands out as a whole.
            let (front, back) = if ft.rem_euclid(500.0) < 10.0 {
                (front + &back, String::new())
            } else {
                (front, back)
            };
            // The figure the bug is on wears the bug's colour.
            let selected = suite.selections.altitude_ft;
            let colour = if selected.is_some_and(|selected| (ft - selected).abs() < 10.0) {
                Theme::CYAN
            } else {
                Theme::WHITE
            };
            let style = flight(FlightCaps::TAPE, colour)
                .of(GroupId::Altitude)
                .left();
            // The readout still covers a number of five large figures that begins further left.
            let left = tape.x + if ft.abs() < 10_000.0 { 23.0 } else { 19.4 };
            c.text(pt(left, at), style, &front);
            let past = left + c.width(style, &front);
            c.text(pt(past, at), style.sized(FlightCaps::MARK), &back);
        }
    });
    ground(ui, scene, &y);
    if let Some(selected) = suite.selections.altitude_ft {
        bug(ui, scene, y(selected));
    }
    minimums(ui, scene, &y);
    pointer(ui, scene, altitude);
}

/// An altitude as it is lettered: its thousands, which stand out, and the rest.
fn figures(ft: f64) -> [String; 2] {
    let thousands = (ft.abs() / 1_000.0).floor();
    let rest = ft.abs() - thousands * 1_000.0;
    let sign = if ft < 0.0 { "-" } else { "" };
    if thousands >= 1.0 {
        [format!("{sign}{thousands:.0}"), format!("{rest:03.0}")]
    } else {
        [sign.to_owned(), format!("{rest:.0}")]
    }
}

/// The hatched ground on the tape, near it.
fn ground(ui: &mut Ui<'_, '_, Act>, scene: &Scene<'_>, y: &impl Fn(f64) -> f32) {
    let tape = scene.at.altitude;
    let flight_data = &scene.suite.flight;
    let (Some(altitude), Some(above)) = (flight_data.altitude_ft, flight_data.above_ground_ft)
    else {
        return;
    };
    let top = y(altitude - above);
    if top >= tape.bottom() {
        return;
    }
    let soil = Rect::new(
        tape.x,
        top.max(tape.y),
        tape.w,
        tape.bottom() - top.max(tape.y),
    );
    ui.canvas.clipped(soil, |c| {
        c.fill(soil, Rgba8::rgba(104, 70, 28, 190));
        c.line(
            pt(soil.x, top),
            pt(soil.right(), top),
            3.0,
            Rgba8::rgb(214, 150, 70),
        );
        let mut x = soil.x - soil.h;
        while x < soil.right() {
            c.line(
                pt(x, soil.bottom()),
                pt(x + soil.h, soil.y),
                1.0,
                Rgba8::rgb(168, 116, 52),
            );
            x += 14.0;
        }
    });
}

fn bug(ui: &mut Ui<'_, '_, Act>, scene: &Scene<'_>, at: f32) {
    let tape = scene.at.altitude;
    let y = at.clamp(tape.y, tape.bottom());
    let x = tape.x;
    let shape = [
        pt(x + 2.0, y - 15.0),
        pt(x + 14.0, y - 15.0),
        pt(x + 14.0, y - 7.0),
        pt(x + 8.0, y),
        pt(x + 14.0, y + 7.0),
        pt(x + 14.0, y + 15.0),
        pt(x + 2.0, y + 15.0),
    ];
    ui.canvas.clipped(tape, |c| {
        c.edged_polygon(&shape, Theme::CYAN, 1.0, Theme::BLACK);
    });
}

/// Colour of the minimums' bug and value.
pub(super) const fn minimums_colour(suite: &Suite) -> Rgba8 {
    match suite.alerts.minimums {
        MinimumsStage::Away => Theme::CYAN,
        MinimumsStage::Near => Theme::WHITE,
        MinimumsStage::Reached => Theme::YELLOW,
    }
}

fn minimums(ui: &mut Ui<'_, '_, Act>, scene: &Scene<'_>, y: &impl Fn(f64) -> f32) {
    let Some(minimums) = scene.suite.selections.minimums_ft else {
        return;
    };
    let tape = scene.at.altitude;
    let at = y(minimums);
    if at < tape.y || at > tape.bottom() {
        return;
    }
    let colour = minimums_colour(scene.suite);
    let x = tape.x;
    let bracket = [
        pt(x + 10.0, at - 18.0),
        pt(x + 10.0, at - 7.0),
        pt(x + 3.0, at),
        pt(x + 10.0, at + 7.0),
        pt(x + 10.0, at + 18.0),
    ];
    ui.canvas.path(&bracket, 3.0, colour);
}

fn pointer(ui: &mut Ui<'_, '_, Act>, scene: &Scene<'_>, altitude: f64) {
    let tape = scene.at.altitude;
    let y = scene.at.centre.y;
    let (left, right) = (tape.x + 12.5, tape.right() - 4.0);
    let split = right - 29.0;
    let body = [
        pt(tape.x + 5.0, y),
        pt(left, y - 7.0),
        pt(left, y - 17.0),
        pt(split, y - 17.0),
        pt(split, y - 29.5),
        pt(right, y - 29.5),
        pt(right, y + 29.5),
        pt(split, y + 29.5),
        pt(split, y + 17.0),
        pt(left, y + 17.0),
        pt(left, y + 7.0),
    ];
    ui.canvas
        .edged_polygon(&body, Theme::BLACK, 1.0, PLATE_EDGE);
    let style = flight(FlightCaps::READOUT, Theme::WHITE).of(GroupId::Altitude);
    drum::altitude(
        ui.canvas,
        Rect::new(left, y - 16.5, split - left, 33.0),
        &Window {
            at: Rect::new(split + 0.5, y - 29.0, right - split - 1.0, 58.0),
            ground: Theme::BLACK,
            shade_px: 8.0,
        },
        [style, style.sized(FlightCaps::TAPE)],
        altitude,
    );
}

/// What the plates at the ends of the altitude tape darken to at their foot.
const FOOT: Rgba8 = Rgba8::rgb(37, 41, 56);
/// Share of their height that stays clear.
const CLEAR: f32 = 0.4;

/// The framed plate at the end of the altitude tape, `above` it or below: clear at its top
/// and dark at its foot, whatever the colour of its figures.
fn end_plate(ui: &mut Ui<'_, '_, Act>, plate: Rect, above: bool) {
    let (corner, edge) = (7.0, 1.5);
    let top = if above { plate.y } else { plate.y - corner };
    let whole = Rect::new(plate.x, top, plate.w, plate.h + corner);
    ui.canvas.clipped(plate.inset(-edge / 2.0), |c| {
        let (_, dark) = plate.split_top(plate.h * CLEAR);
        let bands = 12_u8;
        for band in 1..=bands {
            let high = dark.h / f32::from(bands);
            let y = dark.y + f32::from(band - 1) * high;
            // The frame is round at the foot of the plate that ends there.
            let into_corner = (y + high - (whole.bottom() - corner)).clamp(0.0, corner);
            let aside = corner - (corner * corner - into_corner * into_corner).sqrt();
            let share = f32::from(band) / f32::from(bands);
            c.fill(
                Rect::new(dark.x + aside, y, dark.w - 2.0 * aside, high),
                Theme::with_alpha(FOOT, (share * 242.0) as u8),
            );
        }
        let shadow = Theme::with_alpha(Theme::BLACK, 150);
        c.rounded(whole.inset(edge), corner - edge, None, Some((1.0, shadow)));
        c.rounded(whole, corner, None, Some((edge, Theme::EDGE)));
        let y = if above { plate.bottom() } else { plate.y };
        c.line(pt(plate.x, y), pt(plate.right(), y), edge, Theme::EDGE);
    });
}

/// The selected altitude. It flashes as it is approached and when it is left.
fn selected(ui: &mut Ui<'_, '_, Act>, scene: &Scene<'_>) {
    let tape = scene.at.altitude;
    let suite = scene.suite;
    let plate = Rect::new(tape.x, tape.y - 28.0, tape.w, 28.0);
    end_plate(ui, plate, true);
    ui.hit(plate, Act::Enter(Entry::Altitude));
    let y = plate.centre().y;
    let mark = [
        pt(plate.x + 6.0, y - 9.0),
        pt(plate.x + 15.0, y - 9.0),
        pt(plate.x + 10.0, y),
        pt(plate.x + 15.0, y + 9.0),
        pt(plate.x + 6.0, y + 9.0),
    ];
    let alerter = &suite.alerts.altitude;
    let colour = if alerter.deviated() {
        Theme::YELLOW
    } else {
        Theme::CYAN
    };
    ui.canvas.polygon(&mark, colour);
    if lit(scene.now_s, alerter.flash_s) {
        let [front, back] = suite
            .selections
            .altitude_ft
            .map_or_else(|| [NONE_YET.to_owned(), String::new()], figures);
        let style = flight(FlightCaps::TAPE, colour).of(GroupId::Selections);
        ui.canvas.runs(
            pt(plate.right() - 9.0, y),
            Align::Right,
            &[
                (style, &front),
                (style.sized(FlightCaps::MARK), &back),
                (flight(FlightCaps::UNIT, colour), "FT"),
            ],
        );
    }
    marker_beacon(ui, scene, plate);
}

/// The marker beacon, left of the selected altitude.
fn marker_beacon(ui: &mut Ui<'_, '_, Act>, scene: &Scene<'_>, plate: Rect) {
    let Some(marker) = scene.suite.sensed.marker else {
        return;
    };
    if !flash(scene.now_s * 2.0) {
        return;
    }
    let (ground, letter) = match marker {
        0 => (Theme::CYAN, "O"),
        1 => (Theme::YELLOW, "M"),
        _ => (Theme::WHITE, "I"),
    };
    let body = Rect::new(plate.x - 30.0, plate.y + 2.0, 24.0, 24.0);
    ui.canvas.fill(body, ground);
    ui.canvas.text(
        body.centre(),
        flight(FlightCaps::VALUE, Theme::BLACK),
        letter,
    );
}

/// The altimeter setting.
fn setting(ui: &mut Ui<'_, '_, Act>, scene: &Scene<'_>) {
    let tape = scene.at.altitude;
    let suite = scene.suite;
    let plate = Rect::new(tape.x, tape.bottom(), tape.w, 30.0);
    end_plate(ui, plate, false);
    ui.hit(plate, Act::Enter(Entry::Baro));
    let standard = (suite.selections.baro_inhg - STANDARD_INHG).abs() < 0.001;
    if standard && suite.flight.altitude_ft > Some(17_500.0) {
        let colour = setting_colour(ui, scene, plate);
        ui.canvas
            .text(plate.centre(), flight(FlightCaps::MARK, colour), "STD BARO");
    } else {
        setting_figures(ui, scene, plate, [FlightCaps::VALUE, FlightCaps::UNIT]);
    }
}

/// Colour of the altimeter setting on `plate`: cyan while a knob sets it, white while none
/// does, and black on cyan while it follows that of the standby.
fn setting_colour(ui: &mut Ui<'_, '_, Act>, scene: &Scene<'_>, plate: Rect) -> Rgba8 {
    if scene.suite.baro_sync.follows() {
        ui.canvas.fill(plate.inset(3.0), Theme::CYAN);
        Theme::BLACK
    } else if scene.baro_on_knob {
        Theme::CYAN
    } else {
        Theme::WHITE
    }
}

/// The figures of the altimeter setting with their unit, of the sizes `px`, on `plate`.
pub(super) fn setting_figures(
    ui: &mut Ui<'_, '_, Act>,
    scene: &Scene<'_>,
    plate: Rect,
    [px, unit_px]: [f32; 2],
) {
    let suite = scene.suite;
    let colour = setting_colour(ui, scene, plate);
    let inhg = suite.selections.baro_inhg;
    let pressure = suite.settings.units.pressure;
    let text = if pressure.is_metric() {
        format!("{:.0}", inhg * HPA_PER_INHG)
    } else {
        format!("{inhg:.2}")
    };
    let runs = [
        (flight(px, colour).of(GroupId::Air), text.as_str()),
        (flight(unit_px, colour), pressure.letters()),
    ];
    ui.canvas.runs(plate.centre(), Align::Centre, &runs);
}
