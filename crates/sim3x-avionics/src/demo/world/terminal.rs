//! The terminal charts of the demonstration's airport.

use alloc::borrow::ToOwned;
use alloc::vec;
use alloc::vec::Vec;
use libm::cos;

use super::super::FIELD;
use crate::earth::LatLon;
use crate::navdata::{ChartScale, TerminalChart, TerminalChartKind as Kind};

/// Width of a page as a part of its height.
const ASPECT: f64 = 0.652;
/// Height of a page on the sheet, degrees.
const PAGE_DEG: f64 = 0.08;
/// Nautical miles from the top to the bottom of the approach chart, were all of it plan
/// view.
const APPROACH_NM: f64 = 56.0;
/// The same of the airport diagram.
const DIAGRAM_NM: f64 = 2.0;

/// The page at a place in the row of them.
fn page(kind: Kind, name: &str, column: f64) -> TerminalChart {
    let west = column * 0.09;
    TerminalChart {
        name: name.to_owned(),
        kind,
        corners: [
            LatLon::new(PAGE_DEG, west),
            LatLon::new(0.0, west + PAGE_DEG * ASPECT),
        ],
        scale: None,
    }
}

/// The scale of a page that is `high_nm` from top to bottom and has the field in its middle.
fn scale(high_nm: f64, within: [f64; 4], insets: Vec<[f64; 4]>) -> ChartScale {
    let down = -60.0 / high_nm;
    let across = 60.0 * cos(FIELD.lat_deg.to_radians()) / (high_nm * ASPECT);
    ChartScale {
        centre: FIELD,
        across: [0.5, 0.0, across, 0.0, 0.0, 0.0],
        down: [0.5, down, 0.0, 0.0, 0.0, 0.0],
        within,
        insets,
    }
}

/// The charts there are. The airport diagram and the approach are to scale, the approach in
/// its plan view alone, which has the page's middle half.
pub(super) fn charts() -> Vec<TerminalChart> {
    let diagram = scale(DIAGRAM_NM, [0.05, 0.1, 0.95, 0.95], Vec::new());
    let plan_view = [0.05, 0.25, 0.95, 0.75];
    let approach = scale(APPROACH_NM, plan_view, vec![[0.7, 0.65, 0.95, 0.75]]);
    vec![
        TerminalChart {
            scale: Some(diagram),
            ..page(Kind::AirportDiagram, "AIRPORT DIAGRAM", 0.0)
        },
        page(Kind::Departure, "TOWER ONE", 1.0),
        page(Kind::Arrival, "ALPHA TWO", 2.0),
        TerminalChart {
            scale: Some(approach),
            ..page(Kind::Approach, "RNAV (GPS) RWY 09", 3.0)
        },
        page(Kind::Minimums, "TAKEOFF MINIMUMS", 4.0),
        page(Kind::Minimums, "ALTERNATE MINIMUMS", 5.0),
    ]
}
