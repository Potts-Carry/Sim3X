//! The taxiways of the demonstration's airport.

use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use super::FIELD;
use crate::earth::{FEET_PER_NM, LatLon};
use crate::navdata::{SurfaceKind, SurfacePart};

/// The place so many feet east and north of the middle of the runway.
fn at([east_ft, north_ft]: [f64; 2]) -> LatLon {
    let north = FIELD.moved(0.0, north_ft / FEET_PER_NM);
    north.moved(90.0, east_ft / FEET_PER_NM)
}

/// The corners of an area between its south-west and north-east corners.
fn area([west, south]: [f64; 2], [east, north]: [f64; 2]) -> Vec<LatLon> {
    let corners = [[west, south], [west, north], [east, north], [east, south]];
    corners.map(at).to_vec()
}

fn part(kind: SurfaceKind, name: &str, outline: Vec<LatLon>) -> SurfacePart {
    SurfacePart {
        kind,
        name: name.to_owned(),
        note: String::new(),
        outlines: vec![outline],
    }
}

/// A taxiway along the south side of the runway with three ways onto it, a ramp, and a place
/// where aircraft have strayed.
pub(super) fn parts() -> Vec<SurfacePart> {
    const TAXIWAY_FT: f64 = -500.0;
    const HOLD_FT: f64 = -250.0;
    const HALF_FT: f64 = 40.0;
    let mut parts = vec![
        part(
            SurfaceKind::Taxiway,
            "",
            area(
                [-3_038.0, TAXIWAY_FT - HALF_FT],
                [3_038.0, TAXIWAY_FT + HALF_FT],
            ),
        ),
        part(
            SurfaceKind::Ramp,
            "",
            area([400.0, -1_100.0], [1_600.0, TAXIWAY_FT - HALF_FT]),
        ),
        SurfacePart {
            note: "Aircraft leaving the ramp have crossed the hold line of Runway 09-27."
                .to_owned(),
            ..part(
                SurfaceKind::HotSpot,
                "HS1",
                area([-250.0, -700.0], [250.0, -150.0]),
            )
        },
    ];
    let letters = [-1_500.0, 1_000.0].map(|east| ("A", [east, TAXIWAY_FT]));
    let ways_on = [("A1", -2_990.0), ("A2", 0.0), ("A3", 2_990.0)];
    for (_, east) in ways_on {
        let [west, east_side] = [east - HALF_FT, east + HALF_FT];
        parts.push(part(
            SurfaceKind::Taxiway,
            "",
            area([west, TAXIWAY_FT + HALF_FT], [east_side, -50.0]),
        ));
        let line = [[west, HOLD_FT], [east_side, HOLD_FT]].map(at).to_vec();
        parts.push(part(SurfaceKind::HoldLine, "9-27", line));
    }
    let on_the_ways = ways_on.map(|(name, east)| (name, [east, -375.0]));
    for (name, place) in letters.into_iter().chain(on_the_ways) {
        parts.push(part(SurfaceKind::TaxiwayName, name, vec![at(place)]));
    }
    parts
}
