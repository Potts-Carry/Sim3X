//! The archive of a whole cycle, which is too large to keep with the sources. The
//! directories are listed in `SIM3X_NAVDATA_DIRS`, separated as in `PATH`; by default the
//! archive is looked for where the tablet's build leaves it.

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::time::Instant;

use sim3x_avionics::earth::LatLon;
use sim3x_avionics::navdata::{SurfaceKind, SurfacePart};

use super::AirportSurfaces;
use crate::parts::Parts;

const NEWARK: LatLon = LatLon::new(40.6925, -74.1687);
const WILMINGTON: LatLon = LatLon::new(39.6787, -75.6066);
const PHILADELPHIA: LatLon = LatLon::new(39.8721, -75.2407);

fn open() -> AirportSurfaces {
    // Fails when a subscriber is set, which then shows the log just as well.
    tracing_subscriber::fmt().with_test_writer().try_init().ok();
    let kept = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../target/ipad-bundle-resources"
    );
    let directories: Vec<PathBuf> = std::env::var_os("SIM3X_NAVDATA_DIRS").map_or_else(
        || vec![kept.into()],
        |list| std::env::split_paths(&list).collect(),
    );
    let path = Parts::find(&directories).airport_surface;
    let start = Instant::now();
    let read = AirportSurfaces::open_blocking(&path.expect("the archive is there"));
    tracing::info!("list of tiles: {:.1?}", start.elapsed());
    read.expect("it is an archive")
}

fn around(surfaces: &AirportSurfaces, at: LatLon) -> Vec<SurfacePart> {
    // The reach of the widest map that shows taxiways.
    let corners = [225.0, 45.0].map(|course| at.moved(course, 4.5 * std::f64::consts::SQRT_2));
    let start = Instant::now();
    let parts = surfaces.between_blocking(corners);
    let took = start.elapsed();
    let points: usize = parts.iter().flat_map(|p| &p.outlines).map(Vec::len).sum();
    tracing::info!(
        "{at:?}: {} parts of {points} points in {took:.1?}",
        parts.len()
    );
    parts
}

fn names(parts: &[SurfacePart], kind: SurfaceKind) -> BTreeSet<&str> {
    let of_kind = parts.iter().filter(|part| part.kind == kind);
    of_kind.map(|part| part.name.as_str()).collect()
}

#[test]
#[ignore = "needs a cycle of compiled navigation data; see SIM3X_NAVDATA_DIRS"]
fn a_real_archive_has_the_ground_of_real_airports() {
    let surfaces = open();
    let wilmington = around(&surfaces, WILMINGTON);
    let held = names(&wilmington, SurfaceKind::HoldLine);
    assert!(
        held.is_superset(&["1-19", "9-27", "14-32"].into()),
        "{held:?}"
    );
    assert!(names(&wilmington, SurfaceKind::TaxiwayName).len() > 5);
    for at in [NEWARK, PHILADELPHIA] {
        let parts = around(&surfaces, at);
        let spots = parts.iter().filter(|p| p.kind == SurfaceKind::HotSpot);
        for spot in spots.clone() {
            tracing::info!("{} {:?}: {}", spot.name, spot.outlines.len(), spot.note);
            assert!(!spot.note.is_empty() && spot.outlines.iter().all(|o| o.len() > 2));
        }
        assert!(spots.count() > 0);
        assert!(parts.iter().any(|part| part.kind == SurfaceKind::Taxiway));
    }
}
