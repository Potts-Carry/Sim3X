//! The list of terminal charts, out of the archive their pictures are in.
//!
//! `scripts/build-terminal-charts.py` compiles the archive and says how the list is laid
//! out. A display draws the pictures with its map engine, from the same archive.

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;
use sim3x_avionics::earth::LatLon;
use sim3x_avionics::navdata::{ChartScale, TerminalChart, TerminalChartKind};

use crate::archive::{Archive, OnDisk};
use crate::error::NavDataError;

/// The terminal charts of an archive by their airports.
#[derive(Debug, Clone, Default)]
pub(crate) struct TerminalCharts {
    airports: BTreeMap<String, Vec<TerminalChart>>,
    cycle: String,
}

#[derive(Deserialize)]
struct List {
    airports: BTreeMap<String, Vec<Page>>,
}

#[derive(Deserialize)]
struct Page {
    name: String,
    kind: Kind,
    /// North, west, south and east.
    corners: [f64; 4],
    scale: Option<Scale>,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Kind {
    AirportDiagram,
    Minimums,
    Departure,
    Arrival,
    Approach,
}

#[derive(Deserialize)]
struct Scale {
    centre: [f64; 2],
    across: [f64; 6],
    down: [f64; 6],
    within: [f64; 4],
    insets: Vec<[f64; 4]>,
}

impl From<Page> for TerminalChart {
    fn from(page: Page) -> Self {
        let [north, west, south, east] = page.corners;
        Self {
            name: page.name,
            kind: match page.kind {
                Kind::AirportDiagram => TerminalChartKind::AirportDiagram,
                Kind::Minimums => TerminalChartKind::Minimums,
                Kind::Departure => TerminalChartKind::Departure,
                Kind::Arrival => TerminalChartKind::Arrival,
                Kind::Approach => TerminalChartKind::Approach,
            },
            corners: [LatLon::new(north, west), LatLon::new(south, east)],
            scale: page.scale.map(|scale| {
                let [lat, lon] = scale.centre;
                ChartScale {
                    centre: LatLon::new(lat, lon),
                    across: scale.across,
                    down: scale.down,
                    within: scale.within,
                    insets: scale.insets,
                }
            }),
        }
    }
}

impl TerminalCharts {
    /// Reads the list in the archive at `path`.
    pub(crate) fn open_blocking(path: &Path) -> Result<Self, NavDataError> {
        let damaged = |detail| NavDataError::TerminalCharts { detail };
        let archive = Archive::open_blocking(OnDisk::at(path)).map_err(damaged)?;
        let list = archive.metadata_blocking().map_err(damaged)?;
        let list: List =
            serde_json::from_value(list).map_err(|error| damaged(format!("list: {error}")))?;
        let airports = list.airports.into_iter().map(|(ident, pages)| {
            let charts = pages.into_iter().map(TerminalChart::from).collect();
            (ident, charts)
        });
        Ok(Self {
            airports: airports.collect(),
            cycle: archive.cycle_blocking().map_err(damaged)?,
        })
    }

    /// The cycle of the charts.
    pub(crate) fn cycle(&self) -> &str {
        &self.cycle
    }

    /// The charts of the airport `ident`.
    pub(crate) fn of(&self, ident: &str) -> &[TerminalChart] {
        self.airports.get(ident).map_or(&[], Vec::as_slice)
    }
}
