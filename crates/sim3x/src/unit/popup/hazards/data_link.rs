//! What the receiver of the data link says of itself, and how old each of its products is.

use sim_glass::{Canvas, PageCaps, Point, Rect, Theme, Ui, pt};

use sim3x_avionics::Suite;
use sim3x_avionics::sensed::{ReceiverState, TrafficService, WeatherProduct};

use super::super::super::View;
use super::super::super::act::Act;
use super::super::super::forms;
use super::super::super::style::bold;

/// Height of a line.
const LINE_H: f32 = 23.0;
/// Bars of the signal of the ground station.
const BARS: u8 = 4;

/// The products by the names this page has for them, in the order of the alphabet.
const LISTED: [(&str, WeatherProduct); 16] = [
    ("AIRMETs", WeatherProduct::Airmet),
    ("Center WX Advisories", WeatherProduct::CentreAdvisory),
    ("Cloud Tops", WeatherProduct::CloudTops),
    ("Icing", WeatherProduct::Icing),
    ("Lightning", WeatherProduct::Lightning),
    ("METARs", WeatherProduct::Metar),
    ("NEXRAD Radar (CONUS)", WeatherProduct::NationalRadar),
    ("NEXRAD Radar (Regional)", WeatherProduct::RegionalRadar),
    ("NOTAMs", WeatherProduct::Notam),
    ("PIREPs", WeatherProduct::PilotReport),
    ("SIGMETs", WeatherProduct::Sigmet),
    ("TAFs", WeatherProduct::Taf),
    ("Temperatures Aloft", WeatherProduct::Aloft),
    ("TFRs", WeatherProduct::FlightRestriction),
    ("Turbulence", WeatherProduct::Turbulence),
    ("Winds Aloft", WeatherProduct::Aloft),
];

/// Draws the page into its window.
pub(super) fn draw(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, window: Rect) {
    let title = "Data Link Information";
    let inside = ui.window(window, title, Some(Act::Nothing)).inset(6.0);
    let half = ui.canvas.width(bold(PageCaps::TITLE, Theme::WHITE), title) / 2.0;
    let sign = pt(window.centre().x - half - 18.0, window.y + 18.0);
    mast(ui.canvas, sign);

    let suite = view.suite;
    let mut y = inside.y;
    let mut row = |h: f32| {
        let cell = Rect::new(inside.x, y, inside.w, h);
        y += h;
        cell
    };
    for (name, value) in receiver(suite) {
        fact(ui, row(LINE_H), name, &value);
    }
    let pressure = row(LINE_H);
    fact(ui, pressure, "Pressure Altitude", "");
    let right = pt(pressure.right(), pressure.centre().y);
    let style = bold(PageCaps::LABEL, Theme::WHITE);
    forms::measured(ui, right, style, (&pressure_altitude(suite), "FT"));
    let signal = row(LINE_H);
    fact(ui, signal, "Ground Uplink Signal", "");
    bars(ui.canvas, signal, strongest(suite));
    for (name, value) in traffic(suite) {
        fact(ui, row(LINE_H), name, value);
    }
    let rule = row(9.0);
    let middle = rule.centre().y;
    let ends = [pt(rule.x, middle), pt(rule.right(), middle)];
    ui.canvas.path(&ends, 1.0, Theme::EDGE);
    let weather = suite.sensed.weather.as_ref();
    for (name, product) in LISTED {
        let cell = row(LINE_H);
        let within = Rect::new(cell.x + 10.0, cell.y, cell.w - 14.0, cell.h);
        let age = weather.and_then(|weather| weather.age_min(product));
        fact(ui, within, name, &aged(age));
    }
}

/// A name on the left and what it stands at on the right.
fn fact(ui: &mut Ui<'_, '_, Act>, cell: Rect, name: &str, value: &str) {
    let style = bold(PageCaps::LABEL, Theme::WHITE);
    let y = cell.centre().y;
    ui.canvas.text(pt(cell.x, y), style.left(), name);
    ui.canvas.text(pt(cell.right(), y), style.right(), value);
}

fn receiver(suite: &Suite) -> [(&'static str, String); 3] {
    let sensed = &suite.sensed;
    let status = match sensed.data_link.state {
        ReceiverState::Operating => "Connected",
        ReceiverState::Standby => "Standby",
        ReceiverState::Unavailable => "Unavailable",
        ReceiverState::Failed => "Not Connected",
    };
    // The navigator tells it where it is. Only where there is none has it an antenna for
    // satellites itself.
    let position = match sensed.navigator.fix {
        Some(_) if suite.aircraft.navigators.external => "Valid (External)",
        Some(_) => "Valid (Internal)",
        None => "Not Valid",
    };
    [
        ("Device", "ADS-B Transponder".to_owned()),
        ("Status", status.to_owned()),
        ("GPS Position", position.to_owned()),
    ]
}

fn pressure_altitude(suite: &Suite) -> String {
    let air = suite.sensed.air;
    air.map_or_else(
        || "_____".to_owned(),
        |air| format!("{:.0}", air.pressure_alt_ft),
    )
}

fn traffic(suite: &Suite) -> [(&'static str, &'static str); 2] {
    let service = suite.sensed.traffic_service();
    let given = |from| {
        if service >= from {
            "Enabled"
        } else {
            "Disabled"
        }
    };
    [
        ("TIS-B Traffic Data", given(TrafficService::Full)),
        ("Air-To-Air Traffic", given(TrafficService::AirToAir)),
    ]
}

/// How many bars the ground station that is heard best fills.
fn strongest(suite: &Suite) -> u8 {
    let link = &suite.sensed.data_link;
    let best = link.stations.iter().map(|station| station.signal);
    let best = best.max_by(f32::total_cmp);
    match best {
        // Something may be heard without the receiver telling from where.
        None => u8::from(link.uplink),
        Some(best) => (best * f32::from(BARS)).ceil().clamp(1.0, 4.0) as u8,
    }
}

fn bars(c: &mut Canvas<'_>, cell: Rect, filled: u8) {
    for bar in 0..BARS {
        let from_right = f32::from(BARS - bar) * 19.0;
        let at = Rect::new(cell.right() - from_right, cell.y + 4.0, 16.0, 14.0);
        if bar < filled {
            c.fill(at, Theme::GREEN);
        }
        c.frame(at, 1.0, Theme::WHITE);
    }
}

/// An age in hours and minutes, behind the present; dashes where nothing has come.
fn aged(age_min: Option<f64>) -> String {
    age_min.map_or_else(
        || "__:__".to_owned(),
        |age| {
            let minutes = age.max(0.0) as u32;
            format!("-{:02}:{:02}", minutes / 60, minutes % 60)
        },
    )
}

/// A mast that sends.
fn mast(c: &mut Canvas<'_>, at: Point) {
    let to = |x: f32, y: f32| pt(at.x + x, at.y + y);
    c.path(
        &[to(-5.0, 10.0), to(0.0, -4.0), to(5.0, 10.0)],
        1.8,
        Theme::WHITE,
    );
    c.line(to(-3.0, 4.0), to(3.0, 4.0), 1.2, Theme::WHITE);
    for side in [-1.0_f32, 1.0] {
        for far in [4.0_f32, 8.0] {
            let wave = [
                to(side * far, -4.0 - far * 0.7),
                to(side * far * 1.3, -4.0),
                to(side * far, -4.0 + far * 0.7),
            ];
            c.path(&wave, 1.4, Theme::CYAN);
        }
    }
}
