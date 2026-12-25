use std::path::{Path, PathBuf};

use super::Parts;
use crate::error::NavDataError;
use crate::fixtures::Directory;

#[test]
fn each_part_comes_from_the_first_directory_that_has_it() {
    let (first, second) = (Directory::new("first"), Directory::new("second"));
    first.write("cifp_procedures.bin", b"first");
    second.write("cifp_procedures.bin", b"second");
    second.write("nasr_waypoints.bin", b"waypoints");
    // The cycle is that of the pack's own directory, not of the first one searched.
    first.write("manifest.json", br#"{"airac_code": "2610"}"#);
    second.write("manifest.json", br#"{"airac_code": "2611"}"#);
    let parts = Parts::find(&[first.0.clone(), second.0.clone()]);
    assert_eq!(parts.procedures.as_deref(), Some(&b"first"[..]));
    assert_eq!(parts.waypoints.as_deref(), Some(&b"waypoints"[..]));
    assert_eq!(parts.waypoint_cycle.as_deref(), Some("2611"));
    assert!(parts.airspace.is_none());
    assert!(parts.obstacles.is_none());
    assert!(parts.service_levels.is_none());
}

#[test]
fn a_manifest_is_taken_along_without_waypoints_too() {
    let (first, second) = (Directory::new("no-manifest"), Directory::new("areas"));
    first.write("airport_directory.bin", b"directory");
    second.write("airspace_areas.json", b"areas");
    let manifest = second.write("manifest.json", br#"{"airac_code": "2611"}"#);
    let directories = [first.0.clone(), second.0.clone()];
    let parts = Parts::find(&directories);
    assert_eq!(parts.area_cycle.as_deref(), Some("2611"));
    assert_eq!(parts.directory_cycle, None, "that beside it is what counts");
    assert!(Parts::files(&directories).contains(&manifest));
}

#[test]
fn nothing_is_found_where_there_is_nothing() {
    let parts = Parts::find(&[PathBuf::from("/no/such/directory")]);
    assert!(parts.waypoints.is_none() && parts.procedures.is_none());
    assert!(!parts.airports.is_empty(), "the airports are embedded");
}

#[test]
fn an_obstacle_file_is_taken_from_any_path() {
    let directory = Directory::new("obstacles");
    let path = directory.write("10-DE.Dat", b"text");
    let parts = Parts::default().with_obstacle_file(&path);
    let parts = parts.expect("the file is there");
    assert_eq!(parts.obstacles.as_deref(), Some(&b"text"[..]));

    let missing = Parts::default().with_obstacle_file(Path::new("/no/such/file"));
    let error = missing.expect_err("there is no such file");
    assert!(matches!(error, NavDataError::Read { .. }));
    assert!(error.to_string().contains("/no/such/file"), "{error}");
}

#[test]
fn the_files_a_find_reads_make_the_same_parts_elsewhere() {
    let (first, second) = (Directory::new("near"), Directory::new("far"));
    let elsewhere = Directory::new("elsewhere");
    first.write("cifp_procedures.bin", b"first");
    first.write("manifest.json", br#"{"airac_code": "2610"}"#);
    second.write("cifp_procedures.bin", b"second");
    second.write("nasr_waypoints.bin", b"waypoints");
    second.write("airport_surface.pmtiles", b"surfaces");
    second.write("airport_directory.bin", b"directory");
    second.write("manifest.json", br#"{"airac_code": "2611"}"#);
    let directories = [first.0.clone(), second.0.clone()];
    for path in Parts::files(&directories) {
        let name = path.file_name().and_then(|name| name.to_str());
        let name = name.expect("a name").to_owned();
        let mut names = Parts::file_names();
        names.extend(Parts::large_file_names());
        assert!(names.contains(&name));
        elsewhere.write(&name, &std::fs::read(&path).expect("it is there"));
    }
    let (here, there) = (
        Parts::find(&directories),
        Parts::find(std::slice::from_ref(&elsewhere.0)),
    );
    assert_eq!(here.procedures, there.procedures);
    assert_eq!(here.waypoints, there.waypoints);
    assert_eq!(here.waypoint_cycle, there.waypoint_cycle);
    assert_eq!(here.airport_directory.as_deref(), Some(&b"directory"[..]));
    assert_eq!(here.airport_directory, there.airport_directory);
    assert_eq!(here.directory_cycle.as_deref(), Some("2611"));
    assert_eq!(here.directory_cycle, there.directory_cycle);
    // Too large to be held in memory, it is known by its place.
    let near = second.0.join("airport_surface.pmtiles");
    assert_eq!(here.airport_surface, Some(near));
    let copied = elsewhere.0.join("airport_surface.pmtiles");
    assert_eq!(there.airport_surface, Some(copied));
}
