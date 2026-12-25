//! The room on a map that its symbols leave.

use std::collections::BTreeMap;

use sim_glass::{MapProjection, Rect, pt};

use super::super::super::View;
use super::super::super::detail::Shows;
use super::names::Name;
use super::{airports, names};

/// The room that the symbols of a map, their names and the numbers of runways leave for
/// other lettering, and the names of airports, which come first.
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
    /// What the points on `map` leave.
    pub(crate) fn on(view: &View<'_>, map: &MapProjection) -> Self {
        let fms = &view.suite.fms;
        let planned = fms.plan.points.iter().map(|planned| &planned.point);
        let direct = fms.leg.iter().map(|leg| &leg.to.point);
        let points = view.cache.around.with_symbols();
        let points = points.chain(&fms.user_points).chain(planned).chain(direct);
        let places = points.map(|point| map.project(point.at.lat_deg, point.at.lon_deg));
        // A symbol, with its name above it.
        let named = places.map(|at| Rect::centred(pt(at.x, at.y - 8.0), 34.0, 38.0));
        let obstacles = Shows::on(view, map).obstacles();
        let obstacles = view.cache.around.obstacles.iter().filter(|_| obstacles);
        let tops = obstacles.map(|obstacle| {
            let at = map.project(obstacle.at.lat_deg, obstacle.at.lon_deg);
            Rect::centred(pt(at.x, at.y - 6.0), 14.0, 16.0)
        });
        let numbers = airports::number_places(view, map);
        let shown = |rect: &Rect| map.rect.contains(rect.centre());
        let mut taken = named.chain(tops).chain(numbers).filter(shown).collect();
        Self {
            inside: map.rect.inset(4.0),
            names: names::placed(view, map, &mut taken),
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
