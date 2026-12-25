//! What the menu of the map offers: what is drawn, how much of it, and where it is set up.

use sim_glass::{PageCaps, Rect, Rgba8, Theme, Ui, pt};

use sim3x_avionics::suite::settings::{MapSetup, MapType};

use super::super::super::View;
use super::super::super::act::{Act, HazardAct, MapAct, Popup, Setup};
use super::super::super::detail::DECLUTTERED;
use super::super::super::forms::{self, Tile};
use super::super::super::style::bold;
use super::super::weather;
use super::changed;

/// Size of the window, pixels.
pub(crate) const SIZE: [f32; 2] = [548.0, 481.0];
/// Size of a button, pixels.
const BUTTON: [f32; 2] = [120.0, 79.0];
/// From one row or column of buttons to the next, pixels.
const PITCH: [f32; 2] = [136.0, 98.0];
/// Where the first button begins, from the corner of what is inside the window, pixels.
const FIRST: [f32; 2] = [12.0, 17.0];
/// Where the line, the windows that open and the detail begin at the right, pixels.
const RIGHT: [f32; 3] = [284.5, 300.0, 440.5];
/// Width of the detail, pixels.
const DETAIL: f32 = 79.0;

/// Where the setup keeps whether something is drawn.
type Switch = fn(&mut MapSetup) -> &mut bool;

/// Draws the buttons in `inside`.
pub(crate) fn draw(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, inside: Rect) {
    let setup = view.suite.settings.map;
    let origin = pt(inside.x + FIRST[0], inside.y + FIRST[1]);
    charted_as(
        ui,
        setup,
        Rect::new(origin.x, origin.y, PITCH[0] + BUTTON[0], BUTTON[1]),
    );
    let shows: [(&str, Switch); 4] = [
        ("Terrain", |s| &mut s.layers.terrain),
        ("Topo\nShading", |s| &mut s.layers.topography),
        ("Weather", |s| &mut s.layers.weather),
        ("Traffic", |s| &mut s.layers.traffic),
    ];
    let mut tiles: Vec<Tile> = shows.map(|(name, get)| lamp(setup, name, get)).into();
    let animate = Tile::new("Animate\nWeather", Act::Hazard(HazardAct::Animate));
    tiles.insert(3, animate.lamp(view.state.hazards.animated));
    tiles.push(lamp(setup, "Profile\nView", |s| &mut s.profile_view));
    for (index, tile) in (0_u8..).zip(tiles) {
        let [column, row] = [index % 2, index / 2 + 1].map(f32::from);
        let at = pt(origin.x + column * PITCH[0], origin.y + row * PITCH[1]);
        tile.draw(ui, Rect::new(at.x, at.y, BUTTON[0], BUTTON[1]));
    }
    let [rule, windows_at, detail_at] = RIGHT.map(|right| inside.x + right);
    let foot = origin.y + 3.0 * PITCH[1] + BUTTON[1];
    ui.canvas
        .path(&[pt(rule, origin.y), pt(rule, foot)], 1.5, Theme::RULE);
    let open = |name: &str, popup| Tile::new(name, Act::Instead(popup));
    let measure = Act::All(vec![Act::CloseAll, Act::Map(MapAct::Measure)]);
    let windows = [
        open("Set Up\nMap...", Popup::Setup(Setup::Map)),
        Tile::new("Weather\nLegend", weather::legend_act(None)),
        Tile::new("Measure\nDistance", measure),
    ];
    // The figure leaves the second row free.
    for (row, tile) in [0.0, 2.0, 3.0].into_iter().zip(windows) {
        let y = origin.y + row * PITCH[1];
        tile.draw(ui, Rect::new(windows_at, y, BUTTON[0], BUTTON[1]));
    }
    let bar = Rect::new(detail_at, origin.y, DETAIL, foot - origin.y - 5.0);
    detail(ui, view.state.map.declutter, bar);
}

/// A button whose lamp tells whether something is drawn.
fn lamp(setup: MapSetup, name: &str, get: Switch) -> Tile {
    let mut now = setup;
    let on = *get(&mut now);
    let act = changed(setup, |setup| {
        let switch = get(setup);
        *switch = !*switch;
    });
    Tile::new(name, act).lamp(on)
}

/// The chart the map looks like: two buttons in one, the lamp of one of which is lit.
fn charted_as(ui: &mut Ui<'_, '_, Act>, setup: MapSetup, place: Rect) {
    let kinds = [("VFR", MapType::Vfr), ("IFR", MapType::Ifr)];
    let parts = kinds.map(|(name, kind)| {
        let act = changed(setup, |setup| setup.map_type = kind);
        (name, setup.map_type == kind, act)
    });
    forms::parts(ui, place, &parts);
}

/// How much of the map is drawn: a bar that is green from the step that is chosen down.
/// Everything is drawn at its top.
fn detail(ui: &mut Ui<'_, '_, Act>, now: u8, place: Rect) {
    const GREEN: [Rgba8; 2] = [Rgba8::rgb(122, 196, 84), Rgba8::rgb(76, 148, 60)];
    let (head, rest) = place.split_top(57.0);
    let (most, rest) = rest.split_top(22.0);
    let (bar, least) = rest.split_bottom(22.0);
    let bar = Rect::new(bar.x + 3.5, bar.y, bar.w - 8.0, bar.h);
    ui.canvas.fill(place, Theme::PANEL);
    ui.canvas.frame(place, 1.0, Theme::RULE);
    ui.lines(head, "Map\nDetail", bold(PageCaps::LABEL, Theme::WHITE));
    for (plate, name) in [(most, "Most"), (least, "Least")] {
        ui.lines(plate, name, bold(PageCaps::LABEL, Theme::CYAN));
    }
    let step = bar.h / f32::from(DECLUTTERED);
    let filled = bar.split_top(f32::from(now) * step).1;
    let [top, foot] = GREEN;
    if filled.h > 0.0 {
        ui.canvas.shade(filled, top, foot);
    }
    ui.canvas.frame(bar, 1.5, Theme::LABEL);
    ui.hit(most, Act::Map(MapAct::Declutter(0)));
    for index in 1..=DECLUTTERED {
        let part = Rect::new(bar.x, bar.y + f32::from(index - 1) * step, bar.w, step);
        let line = [pt(part.x, part.bottom()), pt(part.right(), part.bottom())];
        ui.canvas.path(&line, 1.5, Theme::LABEL);
        let at = pt(part.centre().x, part.bottom() - 10.0);
        let style = bold(PageCaps::LABEL, Theme::WHITE);
        ui.canvas.text(at, style, &format!("-{index}"));
        ui.hit(part, Act::Map(MapAct::Declutter(index)));
    }
    ui.hit(least, Act::Map(MapAct::Declutter(DECLUTTERED)));
    // Without a filled part the chosen step could not be told from an empty bar.
    let mark = Rect::new(bar.x, bar.y + f32::from(now) * step - 2.0, bar.w, 4.0);
    ui.canvas.fill(mark, Theme::GREEN);
}
