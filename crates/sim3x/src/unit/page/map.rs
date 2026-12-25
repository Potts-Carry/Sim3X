//! The moving map.

mod options;

use sim_glass::{Canvas, GlassError, MapProjection, PageCaps, Rect, Theme, Ui, pt};

use sim3x_avionics::command::{Command, Setting};
use sim3x_avionics::suite::settings::MapSetup;

use super::super::View;
use super::super::act::{Act, MapAct, Page};
use super::super::detail::Shows;
use super::super::painter::Painter;
use super::super::style::bold;
use super::chart_frame::{self, Framing};
use super::{features, layers, picking, terrain, traffic, weather};

pub(crate) use options::{SIZE as MAP_OPTIONS, draw as map_options};

/// The page.
pub(super) fn draw(
    p: &mut Painter<'_>,
    view: &View<'_>,
    area: Rect,
) -> Result<Option<MapProjection>, GlassError> {
    let suite = view.suite;
    let (area, side) = terrain::with_profile(area, suite.settings.map.profile_view);
    let framing = Framing {
        ahead: true,
        ..Framing::of_scale(area, view.state.map.scale_nm())
    };
    let Some(map) = chart_frame::frame(suite, &view.state.map, framing) else {
        p.scene(|ui| layers::no_position(ui.canvas, area))?;
        return Ok(None);
    };
    p.map(chart_frame::ground(view, "page", map));
    let mut room = layers::Room::before_names(view, &map);
    under(p, view, &map, &mut room)?;
    p.scene(|ui| ui.clip(area, |ui| layers::view_ahead(ui.canvas, view, &map)))?;
    over(p, view, &map, &mut room)?;
    let setup = suite.settings.map;
    p.scene(|ui| {
        ui.clip(area, |ui| {
            if setup.compass_arc && view.state.map.centre.is_none() {
                chart_frame::compass_arc(ui, view, &map);
            }
            chart_frame::chrome(ui, view, &map);
            traffic::status(ui.canvas, suite, &map);
            features::draw(ui, view, &map);
            picking::strip(ui, view, &map);
            let mut foot = features::left_h(view, area.w);
            if setup.layers.terrain {
                terrain::scale::draw(ui, view, area, foot);
                foot += terrain::scale::height(view);
            }
            let foot = plan_info(ui, view, area).max(foot);
            weather::ages(ui, view, &map, &weather::shown(view, &map), foot);
        });
        if let Some(side) = side {
            terrain::profile(ui, view, side);
        }
    })?;
    Ok(Some(map))
}

/// The map without what the pilot sees ahead or has turned to.
pub(super) fn ground_and_symbols(
    p: &mut Painter<'_>,
    view: &View<'_>,
    map: &MapProjection,
) -> Result<(), GlassError> {
    let room = &mut layers::Room::before_names(view, map);
    under(p, view, map, room)?;
    over(p, view, map, room)
}

/// What lies on the ground and in the air beneath the symbols.
fn under(
    p: &mut Painter<'_>,
    view: &View<'_>,
    map: &MapProjection,
    room: &mut layers::Room,
) -> Result<(), GlassError> {
    let suite = view.suite;
    let shown = suite.settings.map.layers;
    let products = weather::shown(view, map);
    if shown.terrain {
        p.shade(map.rect, &layers::relief(suite, map, &view.cache.relief))?;
    }
    weather::ground(p, view, map, &products)?;
    p.scene(|ui| ui.hit(map.rect, Act::Map(MapAct::Look)))?;
    let shows = Shows::on(view, map);
    let spaces = layers::airspaces(view, map);
    for part in layers::in_scenes(&spaces) {
        p.scene(|ui| {
            ui.clip(map.rect, |ui| {
                layers::draw_airspaces(ui.canvas, map, part, shows.ground())
            });
        })?;
    }
    // The limits of an airspace matter more than the name of an airport in it.
    let labelled = if shows.altitude_labels() {
        spaces.as_slice()
    } else {
        &[]
    };
    let altitudes = layers::altitude_places(labelled, room);
    room.name_airports(view, map);
    p.scene(|ui| {
        ui.clip(map.rect, |ui| {
            layers::airways(ui.canvas, view, map, room);
            layers::airspace_altitudes(ui.canvas, &altitudes, shows.ground());
            weather::areas(ui.canvas, view, map, &products);
        });
    })
}

/// The symbols, the plan and the aircraft.
fn over(
    p: &mut Painter<'_>,
    view: &View<'_>,
    map: &MapProjection,
    room: &mut layers::Room,
) -> Result<(), GlassError> {
    let suite = view.suite;
    let products = weather::shown(view, map);
    p.scene(|ui| {
        ui.clip(map.rect, |ui| {
            let c = &mut *ui.canvas;
            layers::extensions(c, view, map);
            layers::diagrams(c, view, map);
            layers::surface(c, view, map, room);
        });
    })?;
    // Beneath the names of the places it leads past.
    p.scene(|ui| {
        ui.clip(map.rect, |ui| {
            layers::flown::tracks(ui.canvas, suite, map);
        });
    })?;
    layers::points(p, view, map, room)?;
    p.scene(|ui| {
        ui.clip(map.rect, |ui| {
            let c = &mut *ui.canvas;
            weather::symbols(c, view, map, &products);
            if Shows::on(view, map).obstacles() {
                terrain::obstacles(c, view, map, room);
            }
        });
    })?;
    p.scene(|ui| {
        ui.clip(map.rect, |ui| {
            let c = &mut *ui.canvas;
            layers::flown::proximity(c, view, map);
            // A plan that is being changed is drawn as it will be.
            if view.state.draft.is_none() {
                layers::plan(c, view, map);
            }
            // Over the plan and the names, as in the guide.
            layers::rings(c, suite, map);
            traffic::on_map(c, view, map);
            layers::ownship(c, suite, map);
        });
    })
}

/// What a small map beside the compass shows.
pub(crate) fn small(c: &mut Canvas<'_>, view: &View<'_>, map: &MapProjection) {
    let suite = view.suite;
    if let Some(part) = layers::in_scenes(&layers::airspaces(view, map)).first() {
        layers::draw_airspaces(c, map, part, Shows::on(view, map).ground());
    }
    layers::few_points(c, view, map);
    layers::plan(c, view, map);
    traffic::on_map(c, view, map);
    layers::ownship(c, suite, map);
}

/// The two ends of the active leg in a box at the foot of a map, when the pilot wants them
/// there and the pointer's strip leaves the room. Pressing it opens the plan. Gives how much of
/// the map's foot it takes.
pub(super) fn plan_info(ui: &mut Ui<'_, '_, Act>, view: &View<'_>, area: Rect) -> f32 {
    let shown = view.suite.settings.map.plan_info && !view.state.map.points();
    let Some(leg) = view.suite.fms.leg.as_ref().filter(|_| shown) else {
        return 0.0;
    };
    let plate = Rect::centred(pt(area.centre().x, area.bottom() - 26.0), 232.0, 36.0);
    let c = &mut *ui.canvas;
    c.rounded(plate, 6.0, Some(Theme::BLACK), Some((2.0, Theme::EDGE)));
    let at = plate.centre();
    let room = plate.w / 2.0 - 26.0;
    let from = pt(plate.x + 14.0, at.y);
    c.text_fitted(
        from,
        bold(PageCaps::ROW, Theme::WHITE).left(),
        room,
        &leg.from_ident,
    );
    let to = pt(plate.right() - 14.0, at.y);
    let name = bold(PageCaps::ROW, Theme::MAGENTA).right();
    c.text_fitted(to, name, room, &leg.to.point.ident);
    let tip = pt(at.x + 9.0, at.y);
    c.line(
        pt(at.x - 9.0, at.y),
        pt(at.x + 3.0, at.y),
        4.0,
        Theme::MAGENTA,
    );
    let head = [pt(at.x + 1.0, at.y - 7.0), tip, pt(at.x + 1.0, at.y + 7.0)];
    c.polygon(&head, Theme::MAGENTA);
    ui.hit(plate, Act::Show(Page::Plan));
    area.bottom() - plate.y
}

/// The act that replaces the map's setup by a changed copy.
pub(super) fn changed(setup: MapSetup, change: impl Fn(&mut MapSetup)) -> Act {
    let mut setup = setup;
    change(&mut setup);
    Act::Send(Command::Set(Setting::Map(setup)))
}
