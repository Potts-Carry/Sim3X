//! The view through the windscreen gives way to a plain sky and ground wherever the ground is
//! not known.

use sim3x_avionics::demo::VARIATION_DEG;
use sim3x_avionics::earth::LatLon;

use super::outside::{NET, asks_for_terrain, horizons, view};
use super::{Crew, full};
use crate::unit::HostTerrain;

/// The line of the horizon over a plain ground and a plain sky.
const COVERED: [usize; 3] = [1, 1, 1];
/// The same over the host's picture.
const OPEN: [usize; 3] = [1, 0, 0];

/// A crew over ground its host has drawn whole.
fn over_whole_ground() -> Crew {
    let mut crew = full();
    crew.unit.set_terrain(HostTerrain::Whole);
    crew.look();
    assert_eq!(horizons(&crew), OPEN);
    crew
}

/// The place `nm` ahead, `side` degrees right of the nose.
fn ahead(crew: &Crew, side: f64, nm: f64) -> LatLon {
    let sensed = &crew.flier.suite.sensed;
    let nose = sensed.attitude.unwrap().heading_deg.unwrap() + VARIATION_DEG;
    sensed.gps.unwrap().at.moved(nose + side, nm)
}

fn net(crew: &Crew) -> bool {
    !crew.painted_in(view(), NET).is_empty()
}

/// The picture of a host does not show what it lacks. The display goes on asking for it, or
/// it would never become whole.
#[test]
fn a_picture_of_the_ground_that_is_not_whole_is_covered_and_asked_for_all_the_same() {
    let mut crew = full();
    let of_host = |crew: &mut Crew, terrain| {
        crew.unit.set_terrain(terrain);
        crew.look();
        (asks_for_terrain(crew.frame()), horizons(crew), net(crew))
    };
    let turns = [
        (HostTerrain::Absent, (false, COVERED, true)),
        (HostTerrain::Coming, (true, COVERED, false)),
        (HostTerrain::Whole, (true, OPEN, true)),
        (HostTerrain::Coming, (true, COVERED, false)),
    ];
    for (terrain, seen) in turns {
        assert_eq!(of_host(&mut crew, terrain), seen, "{terrain:?}");
    }
}

#[test]
fn ground_not_known_here_or_ahead_covers_the_view() {
    let places = [
        (0.0, 0.0, COVERED),
        (0.0, 1.5, COVERED),
        (-30.0, 1.5, COVERED),
        (30.0, 1.5, COVERED),
        (0.0, 8.0, OPEN),
        (180.0, 1.5, OPEN),
    ];
    for parked in [false, true] {
        for (side, nm, seen) in places {
            let mut crew = over_whole_ground();
            if parked {
                crew.flier.fault = |sensed| sensed.gps.as_mut().unwrap().ground_speed_kt = 0.0;
            }
            crew.flier.world.uncharted = vec![(ahead(&crew, side, nm), 0.2)];
            crew.pass(3.0);
            assert_eq!(horizons(&crew), seen, "{nm} NM at {side}, parked {parked}");
            assert!(asks_for_terrain(crew.frame()));
        }
    }
}

/// Longer than one look at the ground holds, and shorter than an answer must last.
const LOOK_S: f64 = 1.25;

/// What the view shows at each of the next three looks.
fn looks(crew: &mut Crew) -> [[usize; 3]; 3] {
    [(); 3].map(|()| {
        crew.pass(LOOK_S);
        horizons(crew)
    })
}

#[test]
fn the_view_does_not_come_and_go_at_the_edge_of_the_known_ground() {
    let mut crew = over_whole_ground();
    let hole = |crew: &Crew| vec![(ahead(crew, 0.0, 1.0), 0.2)];
    for look in 0..8 {
        let unknown = look % 2 == 0;
        crew.flier.world.uncharted = if unknown { hole(&crew) } else { Vec::new() };
        crew.pass(LOOK_S);
        assert_eq!(horizons(&crew), OPEN, "look {look}");
    }
    crew.flier.world.uncharted = hole(&crew);
    assert_eq!(looks(&mut crew), [OPEN, OPEN, COVERED]);
    crew.flier.world.uncharted.clear();
    assert_eq!(looks(&mut crew), [COVERED, COVERED, OPEN]);
}

#[test]
fn put_down_elsewhere_the_view_does_not_wait() {
    let mut crew = over_whole_ground();
    let here = crew.flier.at;
    let there = here.moved(0.0, 60.0);
    crew.flier.world.uncharted = vec![(there, 10.0)];
    for (at, seen) in [(there, COVERED), (here, OPEN)] {
        crew.flier.at = at;
        crew.pass(0.1);
        assert_eq!(horizons(&crew), seen);
    }
}

/// The net needs heights all around. They may come while the aircraft stands.
#[test]
fn the_net_lies_over_the_ground_as_soon_as_its_heights_are_known() {
    let mut crew = over_whole_ground();
    let here = crew.flier.at;
    let there = here.moved(0.0, 60.0);
    crew.flier.world.uncharted = vec![(there.moved(180.0, 4.0), 0.5)];
    for (known, seen) in [(false, false), (true, true)] {
        if known {
            crew.flier.world.uncharted.clear();
        }
        crew.flier.at = there;
        crew.pass(LOOK_S);
        assert_eq!((horizons(&crew), net(&crew)), (OPEN, seen));
    }
}
