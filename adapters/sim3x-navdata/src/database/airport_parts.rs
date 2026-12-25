//! What a database has of airports beyond their runways and frequencies.

use std::path::PathBuf;

use sim3x_avionics::navdata::{Edition, Holds};

use super::build::sound;
use crate::directory::Directory;
use crate::editions::{self, coverage};
use crate::error::NavDataError;
use crate::surface::AirportSurfaces;
use crate::terminal::TerminalCharts;

/// The directory, the surfaces and the terminal charts of airports.
#[derive(Clone)]
pub(super) struct AirportParts {
    pub(super) directory: Option<Directory>,
    pub(super) surfaces: Option<AirportSurfaces>,
    pub(super) terminal: TerminalCharts,
}

impl AirportParts {
    /// Reads the archives of surfaces and of terminal charts at two paths, and keeps `directory`.
    pub(super) fn read(
        [surfaces, terminal]: [Option<PathBuf>; 2],
        directory: Option<Directory>,
        (problems, editions): (&mut Vec<NavDataError>, &mut Vec<Edition>),
    ) -> Self {
        let surfaces =
            surfaces.and_then(|path| sound(AirportSurfaces::open_blocking(&path), problems));
        let terminal =
            terminal.and_then(|path| sound(TerminalCharts::open_blocking(&path), problems));
        let cycles = [
            (
                coverage::TAXIWAYS,
                Holds::Taxiways,
                surfaces.as_ref().map(|read| read.cycle()),
            ),
            (
                coverage::TERMINAL_CHARTS,
                Holds::TerminalCharts,
                terminal.as_ref().map(|read| read.cycle()),
            ),
        ];
        editions.extend(cycles.into_iter().filter_map(|(coverage, holds, cycle)| {
            Some(editions::of_cycle(coverage, cycle?).holding(holds))
        }));
        Self {
            directory,
            surfaces,
            terminal: terminal.unwrap_or_default(),
        }
    }
}
