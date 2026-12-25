//! More weather than a map can draw: what lies on it comes before what lies elsewhere.

use sim3x_avionics::earth::LatLon;
use sim3x_avionics::sensed::Weather;

use super::super::crew::Crew;
use super::super::drawn::{on_screen, projection};
use super::super::ink::Ink;
use crate::unit::act::{Page, Tabs};
use sim_glass::{Point, Theme};

const LIGHTNING: usize = 4;
/// Puts many reports of a product before those there are, all far away.
type AmongOthers = fn(&mut Weather);

/// The products whose reports are drawn one by one.
const REPORTED: [(usize, AmongOthers); 4] = [
    (5, |weather| elsewhere(&mut weather.metars, |of| &mut of.at)),
    (6, |weather| {
        let far = |at: &LatLon| LatLon::new(at.lat_deg - FAR_DEG, at.lon_deg);
        let mut others = weather.advisories.clone();
        for other in &mut others {
            other.outline = other.outline.iter().map(far).collect();
        }
        let others = others.iter().cycle().take(MANY).cloned();
        weather.advisories = others.chain(weather.advisories.drain(..)).collect();
    }),
    (10, |weather| {
        elsewhere(&mut weather.pilot_reports, |of| &mut of.at);
    }),
    (LIGHTNING, |weather| {
        elsewhere(&mut weather.lightning.of, |of| of);
    }),
];
const MANY: usize = 2_000;
const FAR_DEG: f64 = 20.0;

/// Puts many of the same before `reports`, all far to the south.
fn elsewhere<T: Clone>(reports: &mut Vec<T>, at: fn(&mut T) -> &mut LatLon) {
    let mut others: Vec<T> = reports.iter().cycle().take(MANY).cloned().collect();
    for other in &mut others {
        at(other).lat_deg -= FAR_DEG;
    }
    others.append(reports);
    *reports = others;
}

fn on_page(product: usize, change: impl FnOnce(&mut Weather)) -> Crew {
    let mut crew = Crew::aboard();
    change(crew.flier.weather.as_mut().unwrap());
    crew.unit.state.map.range = 15;
    crew.unit.state.tabs.insert(Tabs::Weather, product);
    crew.unit.state.show(Page::Weather);
    crew.pass(0.2);
    crew
}

#[test]
fn what_is_far_away_takes_no_room_from_what_is_on_the_map() {
    for (product, among_others) in REPORTED {
        let alone = on_page(product, |_| {});
        let among = on_page(product, among_others);
        let drawn = |crew: &Crew| {
            let ink = Ink::of(crew.frame());
            [ink.lines.len(), ink.fills.len(), ink.rings.len()]
        };
        assert_eq!(drawn(&among), drawn(&alone), "product {product}");
    }
}

#[test]
fn no_storm_on_the_map_is_without_a_flash() {
    // Every tenth of a degree for three degrees round the aircraft, from the south.
    let field = |weather: &mut Weather, at: LatLon| {
        let step = |n: usize| (n as f64 - 30.0) / 10.0;
        let places = (0..61 * 61).map(|n| [step(n / 61), step(n % 61)]);
        let places = places.map(|[north, east]| LatLon::new(at.lat_deg + north, at.lon_deg + east));
        weather.lightning.of = places.collect();
    };
    let at = Crew::aboard().flier.at;
    let crew = on_page(LIGHTNING, |weather| field(weather, at));
    let map = projection(&crew);
    let ink = Ink::of(crew.frame());
    let flashes = ink.fills.iter().filter(|fill| fill.colour == Theme::YELLOW);
    let flashes: Vec<Point> = flashes.map(|fill| fill.at).collect();
    let strikes = &crew.flier.weather.as_ref().unwrap().lightning.of;
    let on_map = strikes.iter().map(|place| on_screen(&map, *place));
    let mut seen = 0;
    for strike in on_map.filter(|at| map.rect.inset(40.0).contains(*at)) {
        let near = |flash: &Point| (flash.x - strike.x).hypot(flash.y - strike.y) < 60.0;
        assert!(flashes.iter().any(near), "none by {strike:?}");
        seen += 1;
    }
    assert!(seen > 400, "{seen}");
}
