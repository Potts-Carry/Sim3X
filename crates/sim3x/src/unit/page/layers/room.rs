//! The room on a map that its symbols leave.

use std::collections::BTreeMap;

use sim_glass::{MapProjection, PageCaps, Rect, pt};

use super::super::super::View;
use super::super::super::detail::Shows;
use super::names::Name;
use super::{airports, names};

/// The room that the symbols of a map, their names and the numbers of runways leave for
/// other lettering, and the names of airports.
#[derive(Debug, Clone)]
pub(crate) struct Room {
    inside: Rect,
    taken: Vec<Rect>,
    /// The names of airports that stand there, by the airports' identifiers.
    names: BTreeMap<String, Name>,
}

/// Whether two places share anything.
pub(super) fn overlap(a: &Rect, b: &Rect) -> bool {
    a.right() > b.x && b.right() > a.x && a.bottom() > b.y && b.bottom() > a.y
}

impl Room {
    /// What the points on `map` and the names of its airports leave.
    pub(crate) fn on(view: &View<'_>, map: &MapProjection) -> Self {
        let mut room = Self::before_names(view, map);
        room.name_airports(view, map);
        room
    }

    /// Gives the names of the airports their places.
    pub(crate) fn name_airports(&mut self, view: &View<'_>, map: &MapProjection) {
        self.names = names::placed(view, map, &mut self.taken);
    }

    /// What the points on `map` leave, their identifiers with them.
    pub(crate) fn before_names(view: &View<'_>, map: &MapProjection) -> Self {
        let fms = &view.suite.fms;
        let around = &view.cache.around;
        let shows = Shows::on(view, map);
        let marks = around.marks.iter();
        let airports = marks.map(|mark| (&mark.point, names::airport_cap(mark)));
        let navaids = around.navaids.iter();
        let navaids = navaids.map(|mark| (&mark.point, names::NAVAID_CAP));
        let others = around.fixes.iter().chain(&fms.user_points);
        let others = others.map(|point| (point, names::PLACE_CAP));
        let planned = fms.plan.points.iter().map(|planned| &planned.point);
        let planned = planned.chain(fms.leg.iter().map(|leg| &leg.to.point));
        let planned = planned.map(|point| (point, PageCaps::SMALL));
        // A symbol, with its identifier above it.
        let named = airports
            .chain(navaids)
            .chain(others)
            .chain(planned)
            .map(|(point, cap)| {
                let at = map.project(point.at.lat_deg, point.at.lon_deg);
                let cap = names::chosen(&shows, point.kind, cap);
                Rect::centred(pt(at.x, at.y - 9.0), names::wide(&point.ident, cap), 40.0)
            });
        let obstacles = shows.obstacles();
        let obstacles = around.obstacles.iter().filter(|_| obstacles);
        let tops = obstacles.map(|obstacle| {
            let at = map.project(obstacle.at.lat_deg, obstacle.at.lon_deg);
            Rect::centred(pt(at.x, at.y - 6.0), 14.0, 16.0)
        });
        let numbers = airports::number_places(view, map);
        let shown = |rect: &Rect| map.rect.contains(rect.centre());
        let taken = named.chain(tops).chain(numbers).filter(shown).collect();
        Self {
            inside: map.rect.inset(4.0),
            names: BTreeMap::new(),
            taken,
        }
    }

    /// The name that stands under the identifier of the airport `ident`.
    pub(super) fn name(&self, ident: &str) -> Option<&Name> {
        self.names.get(ident)
    }

    /// Takes `plate`, unless something stands there.
    pub(crate) fn take(&mut self, plate: Rect) -> bool {
        let corners = [pt(plate.x, plate.y), pt(plate.right(), plate.bottom())];
        let whole = corners.iter().all(|at| self.inside.contains(*at));
        let free = whole && !self.taken.iter().any(|other| overlap(other, &plate));
        if free {
            self.taken.push(plate);
        }
        free
    }
}
