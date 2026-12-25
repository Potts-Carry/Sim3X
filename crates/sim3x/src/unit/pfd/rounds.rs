//! The flight instruments as round gauges: airspeed, altimeter, turn coordinator and
//! vertical speed round the attitude indicator.

use sim_glass::{Align, FlightCaps, GroupId, LayerId, Point, Rect, Rgba8, Theme, Ui, polar, pt};

use sim3x_avionics::aircraft::SpeedUnit;

use super::super::act::{Act, Entry};
use super::super::style::flight;
use super::Scene;
use super::airspeed::{ALIVE_KT, held_kt, true_airspeed};
use super::vertical::held_fpm;

/// Radius of the large dials.
const LARGE: f32 = 128.0;
/// Radius of the small ones.
const SMALL: f32 = 104.0;
/// Steps of the airspeed's scale.
const SPEED_STEPS: u8 = 30;

/// A dial's scale: its ends, and the angles they lie at in degrees clockwise from up.
#[derive(Clone, Copy)]
struct Dial {
    centre: Point,
    radius: f32,
    ends: [f64; 2],
    sweep: [f32; 2],
}

impl Dial {
    fn angle(&self, value: f64) -> f32 {
        let [low, high] = self.ends;
        let share = ((value - low) / (high - low)).clamp(0.0, 1.0) as f32;
        (self.sweep[0] + (self.sweep[1] - self.sweep[0]) * share).to_radians()
    }

    fn at(&self, value: f64, inset: f32) -> Point {
        polar(self.centre, self.radius - inset, self.angle(value))
    }

    fn face(&self, ui: &mut Ui<'_, '_, Act>) {
        ui.canvas
            .disc(self.centre, self.radius, Rgba8::rgb(12, 13, 15));
        ui.canvas.ring(self.centre, self.radius, 3.0, Theme::EDGE);
    }

    fn band(&self, ui: &mut Ui<'_, '_, Act>, from: f64, to: f64, inset: f32, colour: Rgba8) {
        let start = self.angle(from);
        let arc = [start, self.angle(to) - start];
        ui.canvas
            .arc(self.centre, self.radius - inset, arc, 6.0, colour);
    }

    fn tick(&self, ui: &mut Ui<'_, '_, Act>, value: f64, long: f32) {
        ui.canvas.line(
            self.at(value, 5.0),
            self.at(value, 5.0 + long),
            2.0,
            Theme::WHITE,
        );
    }

    fn hand(&self, ui: &mut Ui<'_, '_, Act>, angle: f32, length: f32, width: f32) {
        let tip = polar(self.centre, length, angle);
        let side = |s: f32| polar(self.centre, width, angle + s * std::f32::consts::FRAC_PI_2);
        let tail = polar(self.centre, -length * 0.16, angle);
        ui.canvas.edged_polygon(
            &[tip, side(1.0), tail, side(-1.0)],
            Theme::WHITE,
            1.0,
            Theme::BLACK,
        );
        ui.canvas.disc(self.centre, 6.0, Theme::LABEL);
    }
}

pub(super) fn draw(ui: &mut Ui<'_, '_, Act>, scene: &Scene<'_>) {
    ui.canvas.layer(LayerId::Tapes);
    let at = scene.at.centre;
    let upper = at.y - 28.0;
    let lower = scene.at.compass.y + 12.0;
    airspeed(ui, scene, pt(at.x - 300.0, upper));
    altimeter(ui, scene, pt(at.x + 300.0, upper));
    turn(ui, scene, pt(at.x - 300.0, lower));
    climb(ui, scene, pt(at.x + 300.0, lower));
    ui.canvas.layer(LayerId::Annunciation);
}

fn airspeed(ui: &mut Ui<'_, '_, Act>, scene: &Scene<'_>, centre: Point) {
    let speeds = &scene.suite.aircraft.speeds;
    let unit = scene.suite.aircraft.speed_unit;
    let (dial, [first, step]) = airspeed_dial(centre, unit);
    dial.face(ui);
    dial.band(
        ui,
        speeds.stall_clean_kt,
        speeds.rough_air_kt,
        9.0,
        Theme::GREEN,
    );
    dial.band(
        ui,
        speeds.rough_air_kt,
        speeds.never_exceed_kt,
        9.0,
        Theme::YELLOW,
    );
    let limit_kt = scene
        .suite
        .sensed
        .air
        .map(|air| speeds.never_exceed_in(&air));
    if let Some(limit_kt) = limit_kt.filter(|kt| *kt < speeds.never_exceed_kt) {
        dial.band(ui, limit_kt, speeds.never_exceed_kt, 9.0, Theme::RED);
    }
    dial.band(
        ui,
        speeds.stall_flaps_kt,
        speeds.full_flaps_kt,
        17.0,
        Theme::WHITE,
    );
    for mark in 0..=SPEED_STEPS {
        let value = first + f64::from(mark) * step;
        let kt = unit.to_kt(value);
        let whole = mark % 2 == 0;
        dial.tick(ui, kt, if whole { 18.0 } else { 11.0 });
        if value % (4.0 * step) == 0.0 {
            let style = flight(FlightCaps::MARK, Theme::WHITE).of(GroupId::Air);
            ui.canvas
                .text(dial.at(kt, 39.0), style, &format!("{value:.0}"));
        }
    }
    let red = speeds.never_exceed_kt;
    ui.canvas
        .line(dial.at(red, 3.0), dial.at(red, 24.0), 4.0, Theme::RED);
    let Some(air) = scene.suite.sensed.air else {
        super::airspeed::failed(ui, Rect::centred(centre, 150.0, 150.0), "AIRSPEED\nFAIL");
        return;
    };
    value(
        ui,
        pt(centre.x, centre.y + 40.0),
        &format!("{:.0}", unit.of_kt(air.ias_kt)),
        unit.label(),
        GroupId::Air,
    );
    true_speed(ui, scene, pt(centre.x, centre.y + 66.0));
    if let Some(kt) = held_kt(scene.suite) {
        let text = format!("{:.0}", unit.of_kt(kt));
        held(ui, &dial, kt, &text, unit.label());
    }
    dial.hand(ui, dial.angle(air.ias_kt), LARGE - 20.0, 5.0);
}

/// The true airspeed, on the dial of the indicated one.
fn true_speed(ui: &mut Ui<'_, '_, Act>, scene: &Scene<'_>, at: Point) {
    let Some(tas) = true_airspeed(scene.suite) else {
        super::crossed(ui, Rect::centred(at, 74.0, 20.0), "TAS");
        return;
    };
    let figures = flight(FlightCaps::LABEL, Theme::WHITE).of(GroupId::Air);
    let name = (flight(FlightCaps::UNIT, Theme::LABEL), "TAS ");
    ui.canvas
        .runs(at, Align::Centre, &[name, (figures, tas.as_str())]);
}

/// The dial of the airspeed, whose marks are in knots, with the first value of its scale and
/// the step between two in `unit`.
fn airspeed_dial(centre: Point, unit: SpeedUnit) -> (Dial, [f64; 2]) {
    let step = match unit {
        SpeedUnit::Knots | SpeedUnit::MilesPerHour => 5.0,
        SpeedUnit::KilometresPerHour => 10.0,
    };
    // The scale begins with a long mark, no slower than what is known of an airspeed.
    let first = (unit.of_kt(ALIVE_KT) / step / 2.0).ceil() * 2.0 * step;
    let last = first + f64::from(SPEED_STEPS) * step;
    let dial = Dial {
        centre,
        radius: LARGE,
        ends: [first, last].map(|value| unit.to_kt(value)),
        sweep: [20.0, 335.0],
    };
    (dial, [first, step])
}

/// What the director holds: a mark at the rim, and the figure above the gauge.
fn held(ui: &mut Ui<'_, '_, Act>, dial: &Dial, value: f64, text: &str, unit: &str) {
    ui.canvas.disc(dial.at(value, 4.0), 6.0, Theme::CYAN);
    let above = pt(dial.centre.x, dial.centre.y - dial.radius - 15.0);
    let plate = Rect::centred(above, 84.0, 22.0);
    ui.canvas.fill(plate, Theme::BLACK);
    ui.canvas.frame(plate, 1.5, Theme::EDGE);
    let cyan = flight(FlightCaps::MARK, Theme::CYAN);
    let runs = [
        (cyan.of(GroupId::ApTargets), text),
        (cyan.sized(FlightCaps::FINE), unit),
    ];
    ui.canvas.runs(above, Align::Centre, &runs);
}

fn value(ui: &mut Ui<'_, '_, Act>, at: Point, text: &str, unit: &str, group: GroupId) {
    let plate = Rect::centred(at, 74.0, 24.0);
    ui.canvas.fill(plate, Theme::BLACK);
    ui.canvas.frame(plate, 1.0, Theme::EDGE);
    ui.canvas.runs(
        at,
        Align::Centre,
        &[
            (flight(FlightCaps::MARK, Theme::WHITE).of(group), text),
            (flight(FlightCaps::FINE, Theme::WHITE), unit),
        ],
    );
}

fn altimeter(ui: &mut Ui<'_, '_, Act>, scene: &Scene<'_>, centre: Point) {
    let dial = Dial {
        centre,
        radius: LARGE,
        ends: [0.0, 10.0],
        sweep: [0.0, 360.0],
    };
    dial.face(ui);
    for step in 0..50_u8 {
        let hundreds = f64::from(step) / 5.0;
        let whole = step % 5 == 0;
        dial.tick(ui, hundreds, if whole { 18.0 } else { 10.0 });
        if whole {
            let style = flight(FlightCaps::VALUE, Theme::WHITE).of(GroupId::Altitude);
            ui.canvas
                .text(dial.at(hundreds, 36.0), style, &format!("{hundreds:.0}"));
        }
    }
    let suite = scene.suite;
    let setting = Rect::centred(pt(centre.x, centre.y - 38.0), 84.0, 22.0);
    ui.canvas.fill(setting, Theme::BLACK);
    ui.canvas.frame(setting, 1.0, Theme::EDGE);
    ui.hit(setting.inset(-8.0), Act::Enter(Entry::Baro));
    super::altitude::setting_figures(ui, scene, setting, FlightCaps::MARK, |colour| {
        flight(FlightCaps::FINE, colour)
    });
    let cyan = flight(FlightCaps::MARK, Theme::CYAN);
    if let Some(selected) = suite.selections.altitude_ft {
        let marker = dial.at(selected.rem_euclid(1_000.0) / 100.0, 4.0);
        ui.canvas.disc(marker, 6.0, Theme::CYAN);
    }
    let Some(altitude) = suite.flight.altitude_ft else {
        super::airspeed::failed(ui, Rect::centred(centre, 150.0, 150.0), "ALTITUDE\nFAIL");
        return;
    };
    let text = format!("{:.0}", (altitude / 10.0).round() * 10.0);
    value(
        ui,
        pt(centre.x, centre.y + 42.0),
        &text,
        "FT",
        GroupId::Altitude,
    );
    let turn = |per: f64| dial.angle((altitude / per).rem_euclid(1.0) * 10.0);
    dial.hand(ui, turn(10_000.0), LARGE * 0.5, 7.0);
    dial.hand(ui, turn(1_000.0), LARGE - 20.0, 4.5);
    let selected = Rect::centred(pt(centre.x, centre.y - LARGE - 15.0), 96.0, 24.0);
    ui.canvas.fill(selected, Theme::BLACK);
    ui.canvas.frame(selected, 1.5, Theme::EDGE);
    ui.hit(selected, Act::Enter(Entry::Altitude));
    let selection = suite.selections.altitude_ft;
    let text = selection.map_or_else(
        || super::altitude::NONE_YET.to_owned(),
        |ft| format!("{ft:.0}"),
    );
    ui.canvas.runs(
        selected.centre(),
        Align::Centre,
        &[
            (cyan.of(GroupId::Selections), &text),
            (cyan.sized(FlightCaps::FINE), "FT"),
        ],
    );
}

fn turn(ui: &mut Ui<'_, '_, Act>, scene: &Scene<'_>, centre: Point) {
    let dial = Dial {
        centre,
        radius: SMALL,
        ends: [-1.0, 1.0],
        sweep: [-90.0, 90.0],
    };
    dial.face(ui);
    let Some(attitude) = scene.suite.sensed.attitude else {
        return;
    };
    // A standard rate, three degrees a second, tips the aeroplane to its marks.
    let tip = (attitude.turn_rate_dps / 3.0 * 20.0).clamp(-40.0, 40.0) as f32;
    for side in [-90.0_f32, 90.0] {
        for deg in [0.0_f32, 20.0] {
            let angle = (side + deg * side.signum()).to_radians();
            ui.canvas.line(
                polar(centre, SMALL - 5.0, angle),
                polar(centre, SMALL - 19.0, angle),
                4.0,
                Theme::WHITE,
            );
        }
    }
    for (x, letter) in [(-52.0, "L"), (52.0, "R")] {
        ui.canvas.text(
            pt(centre.x + x, centre.y + 40.0),
            flight(FlightCaps::MARK, Theme::WHITE),
            letter,
        );
    }
    ui.canvas.placed(centre, tip.to_radians(), |c| {
        c.line(pt(-74.0, 0.0), pt(74.0, 0.0), 6.0, Theme::WHITE);
        c.line(pt(-18.0, -12.0), pt(18.0, -12.0), 4.0, Theme::WHITE);
        c.disc(pt(0.0, 0.0), 9.0, Theme::WHITE);
    });
    ui.canvas.text(
        pt(centre.x, centre.y + 82.0),
        flight(FlightCaps::UNIT, Theme::LABEL),
        "2 MIN",
    );
}

fn climb(ui: &mut Ui<'_, '_, Act>, scene: &Scene<'_>, centre: Point) {
    let dial = Dial {
        centre,
        radius: SMALL,
        ends: [-2_000.0, 2_000.0],
        sweep: [-260.0, 80.0],
    };
    dial.face(ui);
    for step in -20..=20_i8 {
        let fpm = f64::from(step) * 100.0;
        let whole = step % 5 == 0;
        dial.tick(ui, fpm, if whole { 15.0 } else { 8.0 });
        if whole {
            let style = flight(FlightCaps::LABEL, Theme::WHITE).of(GroupId::Air);
            let text = format!("{:.0}", fpm.abs() / 100.0);
            ui.canvas.text(dial.at(fpm, 31.0), style, &text);
        }
    }
    ui.canvas.text(
        pt(centre.x + 18.0, centre.y - 24.0),
        flight(FlightCaps::UNIT, Theme::LABEL),
        "100 FPM",
    );
    if let Some(air) = scene.suite.sensed.air {
        if let Some(fpm) = held_fpm(scene.suite) {
            held(ui, &dial, fpm, &format!("{fpm:+.0}"), "FPM");
        }
        dial.hand(ui, dial.angle(air.vs_fpm), SMALL - 16.0, 4.5);
        let text = format!("{:.0}", (air.vs_fpm / 50.0).round() * 50.0);
        value(
            ui,
            pt(centre.x, centre.y + 42.0),
            &text,
            "FPM",
            GroupId::Air,
        );
    }
}
