//! The charts the map draws are those whose cycles the crew is told.

use std::path::PathBuf;

use sim_glass::Chart;
use sim_glass_maps::{ChartArchive, Charts};
use sim3x_avionics::navdata::NavDb;
use tempfile::TempDir;

use super::*;
use crate::panel::{charts, files};

const SECTIONAL: &str = "vfr_sectional.pmtiles";
const HIGH: &str = "ifr_high.pmtiles";
const TERMINAL: &str = "terminal_charts.pmtiles";

/// An archive of pictures without one, which says that it is of `cycle`. One of terminal
/// charts is whole only with a list of the airports in it.
fn archive(cycle: &str) -> Vec<u8> {
    let metadata = format!(r#"{{"name":"Charts AIRAC {cycle}","airports":{{}}}}"#);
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
    archive.extend(metadata.into_bytes());
    archive
}

/// A folder with charts of the cycle 2613, as they were corrected some number of times.
struct Edition {
    folder: TempDir,
    /// The cycle its archives say they are of. The first edition is wrong in that, which tells
    /// the crew the two apart.
    says: &'static str,
}

impl Edition {
    fn corrected(times: u32) -> Self {
        let folder = tempfile::tempdir().unwrap();
        let says = if times == 0 { "2612" } else { "2613" };
        let manifest = format!(
            r#"{{"airac_code": "2613", "authority": "faa_nasr", "correction": {{"number": {times}}}}}"#
        );
        std::fs::write(folder.path().join("manifest.json"), manifest).unwrap();
        for name in [SECTIONAL, HIGH, TERMINAL] {
            std::fs::write(folder.path().join(name), archive(says)).unwrap();
        }
        Self { folder, says }
    }

    fn file(&self, name: &str) -> PathBuf {
        self.folder.path().join(name)
    }
}

/// Asserts that the map draws the sectional chart of `from` and the `others` of another, that
/// the devices beside it are given the same, and that the crew is told of these.
fn assert_drawn(data: &[&Edition], from: &Edition, others: &Edition) {
    let folders = data.iter().map(|edition| edition.folder.path().to_owned());
    let data: Vec<PathBuf> = folders.collect();
    let bench = n642sp(Options {
        data: data.clone(),
        ..Options::default()
    });
    let database = deck(&bench).unwrap().shared_database();
    let wanted = [
        (Chart::Terminal, others.file(TERMINAL)),
        (Chart::HighEnroute, others.file(HIGH)),
        (Chart::Visual, from.file(SECTIONAL)),
    ];
    let drawn = wanted
        .iter()
        .fold(Charts::default(), |charts, (chart, path)| {
            charts.with(*chart, ChartArchive::open_blocking(path).unwrap())
        });
    assert_eq!(charts(database), drawn);
    let wanted = wanted.map(|(_, path)| path);
    assert_eq!(database.chart_files(), wanted);
    let offered = files(&data, database);
    assert!(
        wanted.iter().all(|path| offered.contains(path)),
        "{offered:?}"
    );
    for (called, says) in [
        ("Sectional Charts", from.says),
        ("High Enroute Charts", others.says),
        ("Terminal Charts", others.says),
    ] {
        let told = database.editions().into_iter();
        let told: Vec<_> = told.filter(|it| it.coverage == called).collect();
        assert_eq!(told.len(), 1, "{called}: {:?}", database.editions());
        assert_eq!(told[0].cycle, says, "{called}");
    }
}

#[test]
fn a_correction_of_the_charts_is_drawn_wherever_it_lies() {
    let [first, corrected] = [0, 1].map(Edition::corrected);
    assert_drawn(&[&first, &corrected], &corrected, &corrected);
    assert_drawn(&[&corrected, &first], &corrected, &corrected);
}

/// Each chart by itself: the others of the correction are whole.
#[test]
fn a_damaged_correction_leaves_the_first_edition_on_the_map() {
    let [first, cut, wrong] = [0, 1, 2].map(Edition::corrected);
    let whole = archive(cut.says);
    let short = &whole[..whole.len() - 3];
    std::fs::write(cut.file(SECTIONAL), short).unwrap();
    assert_drawn(&[&cut, &first], &first, &cut);
    let sum = format!("{}  {SECTIONAL}\n", "0".repeat(64));
    std::fs::write(wrong.file(&format!("{SECTIONAL}.sha256")), sum).unwrap();
    assert_drawn(&[&wrong, &first], &first, &wrong);
    assert_drawn(&[&first, &wrong], &first, &wrong);
}
