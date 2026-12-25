//! What the colours and the symbols of the products mean.

use sim_glass::{PageCaps, Point, Rect, Rgba8, Theme, Ui, pt};

use sim3x_avionics::sensed::{AdvisoryKind, AirmetKind, Intensity, Reported, SkyCover};

use super::super::super::View;
use super::super::super::act::{Act, Tabs, WeatherChoice};
use super::super::super::style::bold;
use super::super::chart_frame::dashed;
use super::super::layers;
use super::choice::turner;
use super::product::Product;

/// The products that have a legend: the temperatures are lettered.
const PRODUCTS: [Product; 12] = [
    Product::Radar,
    Product::CloudTops,
    Product::Winds,
    Product::Lightning,
    Product::Metars,
    Product::Airmets,
    Product::CentreAdvisories,
    Product::Sigmets,
    Product::Restrictions,
    Product::PilotReports,
    Product::Turbulence,
    Product::Icing,
];

/// Opens at the legend of `product`.
pub(super) fn turned_to(product: Product) -> Act {
    let at = PRODUCTS.iter().position(|p| *p == product).unwrap_or(0);
    Act::Tab(Tabs::Sky(WeatherChoice::Legend), at)
}

const CHOICE: Tabs = Tabs::Sky(WeatherChoice::Legend);

/// The product whose legend is open.
fn open(view: &View<'_>) -> Product {
    let open = PRODUCTS.get(view.state.tab(CHOICE));
    open.copied().unwrap_or(Product::Radar)
}

/// Size of the window. That of the pilots' reports has more rows than the others.
pub(crate) fn size(view: &View<'_>) -> [f32; 2] {
    let tall = if open(view) == Product::PilotReports {
        400.0
    } else {
        323.0
    };
    [447.0, tall]
}

/// Where the arrows and the name of the product are in the window, and what is beneath.
const HEAD: [[f32; 2]; 2] = [[9.0, 34.0], [429.0, 78.0]];
const BODY: [[f32; 2]; 2] = [[14.0, 124.5], [416.0, 194.0]];

/// The window.
pub(crate) fn draw(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, window: Rect) {
    ui.window(window, "Weather Legend", Some(Act::Nothing));
    let now = view.state.tab(CHOICE);
    let names = PRODUCTS.map(|product| match product {
        Product::Radar => product.short().to_owned(),
        Product::Winds => "Wind".to_owned(),
        _ => product.label().replace('\n', " "),
    });
    let [head, body] = [HEAD, BODY].map(|[at, size]| window.part(at, size));
    turner(ui, (head, 80.5), (now, &names), |to| Act::Tab(CHOICE, to));
    match open(view) {
        Product::CloudTops => clouds(ui, body),
        Product::Winds => winds(ui, body),
        Product::Lightning => {
            let at = row(ui, body, 0, "Strike in the Last 7 Minutes");
            layers::bolt(ui.canvas, at, 13.0);
        }
        Product::Metars => flags(ui, body),
        product @ (Product::Airmets
        | Product::CentreAdvisories
        | Product::Sigmets
        | Product::Restrictions) => outlines(ui, body, product),
        Product::PilotReports => pilot_reports(ui, body),
        Product::Turbulence => {
            let names = ["Light", "Moderate", "Severe", "Extreme"];
            let levels = names.into_iter().zip(2..);
            patches(ui, body, levels, layers::turbulence_colour);
        }
        Product::Icing => {
            let names = ["Trace", "Light", "Moderate", "Heavy"];
            patches(ui, body, names.into_iter().zip(1..), layers::ice_colour);
            let at = row(ui, body, 4, "Supercooled Large Droplets");
            for x in [-16.0, 0.0, 16.0] {
                let colour = layers::LARGE_DROPS;
                ui.canvas.disc(pt(at.x + x, at.y), 3.0, colour);
            }
        }
        _ => radar(ui, body),
    }
}

/// From one row to the next, and the size of a bar of colours, pixels.
const PITCH: f32 = 28.0;
const BAR: [f32; 2] = [206.0, 20.0];

/// The name of a row, and the middle of its symbol, where a bar would have its own.
fn row(ui: &mut Ui<'_, '_, Act>, body: Rect, index: u8, name: &str) -> Point {
    let y = body.y + 12.0 + f32::from(index) * PITCH;
    named(ui, pt(body.x, y), name);
    let [wide, _] = BAR;
    pt(body.right() - wide / 2.0, y)
}

fn named(ui: &mut Ui<'_, '_, Act>, at: Point, name: &str) {
    const ROOM: f32 = 280.0;
    let style = bold(PageCaps::ROW, Theme::WHITE).left();
    ui.canvas.text_fitted(at, style, ROOM, name);
}

/// A bar of colours `tall` pixels high, the least at the left, with what its ends mean.
fn bar(ui: &mut Ui<'_, '_, Act>, at: Point, tall: f32, colours: &[Rgba8], ends: [&str; 2]) {
    let [wide, _] = BAR;
    let step = wide / colours.len().max(1) as f32;
    let left = at.x - wide / 2.0;
    for (index, colour) in colours.iter().enumerate() {
        let cell = Rect::new(
            left + index as f32 * step,
            at.y - tall / 2.0,
            step + 0.5,
            tall,
        );
        ui.canvas.fill(cell, Theme::with_alpha(*colour, 255));
    }
    let style = bold(PageCaps::LABEL, Theme::WHITE);
    let [least, most] = ends;
    let y = at.y + tall / 2.0 + 14.5;
    ui.canvas.text(pt(left, y), style.left(), least);
    ui.canvas.text(pt(left + wide, y), style.right(), most);
}

fn radar(ui: &mut Ui<'_, '_, Act>, body: Rect) {
    const TALL: f32 = 56.0;
    let x = body.right() - BAR[0] / 2.0;
    let colours: Vec<Rgba8> = (1..=7).filter_map(layers::rain_colour).collect();
    let bars = [
        (30.0, "Precipitation", &colours[..], ["Light", "Heavy"]),
        (160.0, "No Radar Coverage", &[layers::NOT_COVERED], ["", ""]),
    ];
    for (down, name, colours, ends) in bars {
        let y = body.y + down;
        named(ui, pt(body.x, y), name);
        bar(ui, pt(x, y), TALL, colours, ends);
    }
    let y = body.y + 107.0;
    let rule = [pt(body.x + 5.0, y), pt(body.right(), y)];
    ui.canvas.path(&rule, 1.0, Theme::RULE);
}

fn clouds(ui: &mut Ui<'_, '_, Act>, body: Rect) {
    let at = row(ui, body, 0, "Cloud Tops");
    // The steps of the forecast: 1,500 feet up to 15,000, then 3,000.
    let steps = (1..=10).map(|step| f64::from(step) * 1_500.0);
    let steps = steps.chain([18_000.0, 21_000.0, 24_000.0]);
    let colours: Vec<Rgba8> = steps.map(layers::cloud_colour).collect();
    bar(ui, at, BAR[1], &colours, ["1,500ft", "24,000ft"]);
}

fn winds(ui: &mut Ui<'_, '_, Act>, body: Rect) {
    let rows = [
        ("Less Than 5 kt", 3.0),
        ("5 kt", 5.0),
        ("10 kt", 10.0),
        ("25 kt", 25.0),
        ("50 kt", 50.0),
        ("70 kt", 70.0),
    ];
    for (index, (name, speed_kt)) in (0_u8..).zip(rows) {
        let y = body.y + 14.0 + f32::from(index) * 32.0;
        named(ui, pt(body.x, y), name);
        let east = std::f32::consts::FRAC_PI_2;
        for x in [262.0, 365.0] {
            layers::barb(ui.canvas, pt(body.x + x, y), east, speed_kt);
        }
    }
}

fn flags(ui: &mut Ui<'_, '_, Act>, body: Rect) {
    let rows = [
        ("VFR", [Some(10.0), None]),
        ("Marginal VFR", [Some(4.0), None]),
        ("IFR", [Some(2.0), None]),
        ("Low IFR", [Some(0.5), None]),
        ("Not Enough Information", [None, None]),
    ];
    for (index, (name, [visibility, ceiling])) in (0_u8..).zip(rows) {
        let at = row(ui, body, index, name);
        let colour = layers::flight_conditions(ceiling, visibility);
        layers::flag(ui.canvas, pt(at.x + 9.0, at.y - 5.0), colour);
    }
}

fn outlines(ui: &mut Ui<'_, '_, Act>, body: Rect, product: Product) {
    let rows: Vec<(&str, AdvisoryKind)> = match product {
        Product::Airmets => AirmetKind::ALL
            .map(|kind| (kind.name(), AdvisoryKind::Airmet(kind)))
            .to_vec(),
        Product::CentreAdvisories => vec![("Center WX Advisory", AdvisoryKind::CentreAdvisory)],
        Product::Restrictions => [("Active", true), ("Not Yet Active", false)]
            .map(|(name, active)| (name, AdvisoryKind::FlightRestriction { active }))
            .to_vec(),
        _ => vec![("SIGMET", AdvisoryKind::Sigmet)],
    };
    for (index, (name, kind)) in (0_u8..).zip(rows) {
        let at = row(ui, body, index, name);
        let ends = [-0.5, 0.5].map(|side| pt(at.x + side * BAR[0], at.y));
        let colour = layers::advisory_colour(kind);
        if product == Product::Restrictions {
            ui.canvas.path(&ends, 3.0, colour);
        } else {
            dashed(ui.canvas, &ends, 2.5, colour);
        }
    }
}

fn patches(
    ui: &mut Ui<'_, '_, Act>,
    body: Rect,
    levels: impl Iterator<Item = (&'static str, u8)>,
    colour: impl Fn(u8) -> Option<Rgba8>,
) {
    for (index, (name, level)) in (0_u8..).zip(levels) {
        let at = row(ui, body, index, name);
        let [wide, tall] = BAR;
        let patch = Rect::centred(at, wide, tall);
        let colour = colour(level).unwrap_or(Theme::BLACK);
        ui.canvas.fill(patch, Theme::with_alpha(colour, 255));
    }
}

fn pilot_reports(ui: &mut Ui<'_, '_, Act>, body: Rect) {
    const ICE: [Intensity; 8] = [
        Intensity::Negligible,
        Intensity::Trace,
        Intensity::TraceToLight,
        Intensity::Light,
        Intensity::LightToModerate,
        Intensity::Moderate,
        Intensity::ModerateToSevere,
        Intensity::Severe,
    ];
    const SKY: [(SkyCover, &str); 7] = [
        (SkyCover::Unknown, "Unknown"),
        (SkyCover::Clear, "Clear"),
        (SkyCover::Few, "Few"),
        (SkyCover::Scattered, "Scattered"),
        (SkyCover::Broken, "Broken"),
        (SkyCover::Overcast, "Overcast"),
        (SkyCover::InCloud, "IMC"),
    ];
    const BUMPS: [Intensity; 7] = [
        Intensity::Negligible,
        Intensity::Light,
        Intensity::LightToModerate,
        Intensity::Moderate,
        Intensity::ModerateToSevere,
        Intensity::Severe,
        Intensity::Extreme,
    ];
    let columns: [(&str, Vec<(Reported, &str)>); 3] = [
        (
            "Icing",
            ICE.map(|how| (Reported::Icing(how), how.name())).to_vec(),
        ),
        (
            "Sky",
            SKY.map(|(cover, name)| (Reported::Sky(cover), name))
                .to_vec(),
        ),
        (
            "Turbulence",
            BUMPS
                .map(|how| (Reported::Turbulence(how), how.name()))
                .to_vec(),
        ),
    ];
    // The names of the sky are short, those of the others long.
    let mut x = body.x;
    for (share, (title, rows)) in [0.37, 0.26, 0.37].into_iter().zip(columns) {
        let wide = body.w * share;
        ui.canvas.text(
            pt(x, body.y + 8.0),
            bold(PageCaps::ROW, Theme::CYAN).left(),
            title,
        );
        for (index, (of, name)) in (0_u8..).zip(rows) {
            let y = body.y + 36.0 + f32::from(index) * 31.0;
            layers::pilot_report(ui.canvas, pt(x + 13.0, y), of);
            let style = bold(PageCaps::SMALL, Theme::WHITE).left();
            ui.canvas
                .text_fitted(pt(x + 30.0, y), style, wide - 34.0, name);
        }
        x += wide;
    }
}
