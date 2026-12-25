use std::collections::BTreeMap;

use sim3x_avionics::earth::LatLon;
use sim3x_avionics::navdata::{NavDb, TerminalChartKind};

use super::TerminalCharts;
use crate::database::Sim3xNavDb;
use crate::error::NavDataError;
use crate::fixtures::Directory;
use crate::fixtures::described;
use crate::parts::Parts;

const LIST: &str = r#"{"name":"Terminal charts, AIRAC 2612","airports":{"KILG":[
{"name":"AIRPORT DIAGRAM","kind":"airport_diagram","corners":[0.08,1.0,0.0,1.05]},
{"name":"ILS OR LOC RWY 01","kind":"approach","corners":[0.08,1.1,0.0,1.15],
"scale":{"centre":[39.7,-75.6],"across":[0.5,0.0,1.0,0.0,0.0,0.0],
"down":[0.5,-1.0,0.0,0.0,0.0,0.0],"within":[0.1,0.2,0.9,0.7],"insets":[[0.7,0.6,0.9,0.7]]}}]}}"#;

fn archive(list: &str) -> Vec<u8> {
    described(12, list, &BTreeMap::from([(5_592_405, vec![1, 2, 3])]))
}

#[test]
fn the_charts_of_an_airport_are_listed_with_their_places() {
    let folder = Directory::new("terminal");
    folder.write("terminal_charts.pmtiles", &archive(LIST));
    let db = Sim3xNavDb::open(std::slice::from_ref(&folder.0));
    let charts = db.terminal_charts("kilg");
    let names: Vec<_> = charts.iter().map(|chart| chart.name.as_str()).collect();
    assert_eq!(names, ["AIRPORT DIAGRAM", "ILS OR LOC RWY 01"]);
    assert_eq!(charts[0].kind, TerminalChartKind::AirportDiagram);
    assert_eq!(charts[0].scale, None);
    assert_eq!(charts[1].corners[0], LatLon::new(0.08, 1.1));
    let scale = charts[1].scale.as_ref().unwrap();
    let [x, y] = scale.place(LatLon::new(39.8, -75.5)).unwrap();
    assert!((x - 0.6).abs() < 1e-9 && (y - 0.4).abs() < 1e-9);
    let in_a_box = LatLon::new(39.55, -75.3);
    assert_eq!(scale.place(in_a_box), None);
    assert!(db.terminal_charts("KXXX").is_empty());
    let editions = db.editions();
    assert!(editions.iter().any(|e| e.coverage == "Terminal Charts"));
}

#[test]
fn an_archive_without_a_list_is_refused() {
    let folder = Directory::new("no-list");
    let bare = archive(r#"{"name":"something else"}"#);
    let whole = archive(LIST);
    for (name, bytes) in [("bare", &bare[..]), ("short", &whole[..140])] {
        let path = folder.write(name, bytes);
        let refused = TerminalCharts::open_blocking(&path).map(|_| "read");
        assert!(
            matches!(refused, Err(NavDataError::TerminalCharts { .. })),
            "{name}: {refused:?}"
        );
    }
}

/// The directories are listed in `SIM3X_NAVDATA_DIRS`, separated as in `PATH`.
#[test]
#[ignore = "needs a compiled archive of terminal charts; see SIM3X_NAVDATA_DIRS"]
fn a_real_archive_places_an_airport_on_its_approach_charts() {
    let list = std::env::var_os("SIM3X_NAVDATA_DIRS").expect("the directories to look in");
    let directories: Vec<_> = std::env::split_paths(&list).collect();
    let path = Parts::find(&directories).terminal_charts;
    let charts = TerminalCharts::open_blocking(&path.expect("the file is there")).unwrap();
    let db = Sim3xNavDb::open(&directories);
    // Charts of each kind, and those of them with a position.
    let mut counted: BTreeMap<String, [u32; 2]> = BTreeMap::new();
    for (ident, charts) in &charts.airports {
        let field = db.airport(ident).unwrap().point.at;
        for chart in charts {
            let [all, placed] = counted.entry(format!("{:?}", chart.kind)).or_default();
            *all += 1;
            if let Some(scale) = &chart.scale {
                assert!(scale.place(field).is_some(), "{ident} {}", chart.name);
                *placed += 1;
            }
        }
    }
    let of = |kind| counted[&format!("{kind:?}")];
    let [approaches, on_approaches] = of(TerminalChartKind::Approach);
    assert!(approaches > 50 && on_approaches > 50, "{counted:?}");
    let [diagrams, on_diagrams] = of(TerminalChartKind::AirportDiagram);
    assert!(diagrams > 30 && diagrams - on_diagrams <= 1, "{counted:?}");
    for kind in [TerminalChartKind::Minimums, TerminalChartKind::Arrival] {
        assert!(of(kind)[0] > 0, "{counted:?}");
    }
}
