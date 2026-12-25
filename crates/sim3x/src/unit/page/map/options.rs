//! What the menu of the map offers: what is drawn, how much of it, and where it is set up.

use sim_glass::{PageCaps, Rect, Rgba8, Theme, Ui, pt};

use sim3x_avionics::suite::settings::{MapSetup, MapType};

use super::super::super::View;
use super::super::super::act::{Act, HazardAct, HazardWindow, MapAct, Popup, Setup};
use super::super::super::detail::DECLUTTERED;
use super::super::super::forms::Tile;
use super::super::super::style::bold;
use super::super::weather;
use super::changed;

/// Size of the window, pixels.
pub(crate) const SIZE: [f32; 2] = [548.0, 484.0];
/// Size of a button, pixels.
const BUTTON: [f32; 2] = [118.0, 76.0];
/// From one row or column of buttons to the next, pixels.
const PITCH: [f32; 2] = [134.0, 94.0];
/// The columns of buttons at the right: the windows that open, and the detail.
const RIGHT: [f32; 2] = [298.0, 442.0];

/// Where the setup keeps whether something is drawn.
type Switch = fn(&mut MapSetup) -> &mut bool;

/// Draws the buttons in `inside`.
pub(crate) fn draw(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, inside: Rect) {
    let setup = view.suite.settings.map;
    let origin = pt(inside.x + 8.0, inside.y + 12.0);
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
    let rule = inside.x + (PITCH[0] + BUTTON[0] + 8.0 + RIGHT[0]) / 2.0;
    let foot = origin.y + 3.0 * PITCH[1] + BUTTON[1];
    ui.canvas
        .path(&[pt(rule, origin.y), pt(rule, foot)], 1.5, Theme::RULE);
    let open = |name: &str, popup| Tile::new(name, Act::Instead(popup));
    let measure = Act::All(vec![Act::CloseAll, Act::Map(MapAct::Measure)]);
    let windows = [
        open("Set Up\nMap...", Popup::Setup(Setup::Map)),
        open("More...", Popup::Hazard(HazardWindow::MapMore)),
        Tile::new("Weather\nLegend", weather::legend_act(None)),
        Tile::new("Measure\nDistance", measure),
    ];
    for (row, tile) in (0_u8..).zip(windows) {
        let y = origin.y + f32::from(row) * PITCH[1];
        tile.draw(ui, Rect::new(inside.x + RIGHT[0], y, BUTTON[0], BUTTON[1]));
    }
    let wide = inside.right() - inside.x - RIGHT[1] - 8.0;
    let bar = Rect::new(inside.x + RIGHT[1], origin.y, wide, foot - origin.y);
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
    for (index, (name, kind)) in [("VFR", MapType::Vfr), ("IFR", MapType::Ifr)]
        .into_iter()
        .enumerate()
    {
        let act = changed(setup, |setup| setup.map_type = kind);
        let half = place.cell([2, 1], [index, 0], 0.0);
        let tile = Tile::new(name, act).lamp(setup.map_type == kind);
        tile.draw(ui, half);
    }
}

/// How much of the map is drawn: a bar that is green from the step that is chosen down.
/// Everything is drawn at its top.
fn detail(ui: &mut Ui<'_, '_, Act>, now: u8, place: Rect) {
    const GREEN: [Rgba8; 2] = [Rgba8::rgb(122, 196, 84), Rgba8::rgb(76, 148, 60)];
    let (head, rest) = place.split_top(40.0);
    let (most, rest) = rest.split_top(20.0);
    let (bar, least) = rest.split_bottom(20.0);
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
