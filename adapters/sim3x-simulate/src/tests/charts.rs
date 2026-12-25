//! The charts the map draws are those whose cycles the crew is told.

use std::path::{Path, PathBuf};

use sim_glass::Chart;
use sim_glass_maps::{ChartArchive, Charts};
use sim3x_avionics::navdata::NavDb;
use tempfile::TempDir;

use super::*;
use crate::panel::{charts, files};

const SECTIONAL: &str = "vfr_sectional.pmtiles";
const HIGH: &str = "ifr_high.pmtiles";

/// An archive of pictures without one, which says that it is of the cycle 2613.
fn archive() -> Vec<u8> {
    let metadata = br#"{"name":"Charts AIRAC 2613"}"#;
    let mut archive = b"PMTiles\x03".to_vec();
    let root = [0_u8];
    let begins = 127 + root.len() as u64;
    let ends = begins + metadata.len() as u64;
    for (at, bytes) in [
        (127, 1),
        (begins, metadata.len() as u64),
        (ends, 0),
        (ends, 0),
    ] {
        archive.extend([at, bytes].map(u64::to_le_bytes).concat());
    }
    archive.resize(96, 0);
    // Clustered, nothing packed, PNG, one level.
    archive.extend([1, 1, 1, 2, 8, 8]);
    archive.resize(127, 0);
    archive.extend(root);
    archive.extend(metadata);
    archive
}

/// A folder with charts of the cycle 2613 as they were corrected `number` times.
fn edition(number: u32) -> TempDir {
    let folder = tempfile::tempdir().unwrap();
    let manifest = format!(
        r#"{{"airac_code": "2613", "authority": "faa_nasr", "correction": {{"number": {number}}}}}"#
    );
    std::fs::write(folder.path().join("manifest.json"), manifest).unwrap();
    for name in [SECTIONAL, HIGH] {
        std::fs::write(folder.path().join(name), archive()).unwrap();
    }
    folder
}

fn drawn(from: &Path, high_from: &Path) -> Charts {
    let open = |path: PathBuf| ChartArchive::open_blocking(&path).unwrap();
    Charts::default()
        .with(Chart::Visual, open(from.join(SECTIONAL)))
        .with(Chart::HighEnroute, open(high_from.join(HIGH)))
}

/// Asserts that the map draws the sectional chart of `from`, that the other devices are given
/// the same, and that its cycle is told.
fn assert_drawn(data: &[&TempDir], from: &TempDir, high_from: &TempDir) {
    let data: Vec<PathBuf> = data.iter().map(|folder| folder.path().to_owned()).collect();
    let bench = n642sp(Options {
        data: data.clone(),
        ..Options::default()
    });
    let database = deck(&bench).unwrap().shared_database();
    let [from, high_from] = [from, high_from].map(TempDir::path);
    assert_eq!(charts(database), drawn(from, high_from));
    let wanted = [high_from.join(HIGH), from.join(SECTIONAL)];
    assert_eq!(database.chart_files(), wanted);
    let offered = files(&data, database);
    assert!(
        wanted.iter().all(|path| offered.contains(path)),
        "{offered:?}"
    );
    let told = database.editions().into_iter();
    let told: Vec<_> = told
        .filter(|it| it.coverage == "Sectional Charts")
        .collect();
    assert_eq!(told.len(), 1);
    assert_eq!(told[0].cycle, "2613");
}

#[test]
fn a_correction_of_the_charts_is_drawn_wherever_it_lies() {
    let [first, corrected] = [0, 1].map(edition);
    assert_drawn(&[&first, &corrected], &corrected, &corrected);
    assert_drawn(&[&corrected, &first], &corrected, &corrected);
}

/// Each chart by itself: the other one of the correction is whole.
#[test]
fn a_damaged_correction_leaves_the_first_edition_on_the_map() {
    let [first, cut, wrong] = [0, 1, 2].map(edition);
    let whole = archive();
    let short = &whole[..whole.len() - 3];
    std::fs::write(cut.path().join(SECTIONAL), short).unwrap();
    assert_drawn(&[&cut, &first], &first, &cut);
    let sum = format!("{}  {SECTIONAL}\n", "0".repeat(64));
    std::fs::write(wrong.path().join(format!("{SECTIONAL}.sha256")), sum).unwrap();
    assert_drawn(&[&wrong, &first], &first, &wrong);
    assert_drawn(&[&first, &wrong], &first, &wrong);
}
