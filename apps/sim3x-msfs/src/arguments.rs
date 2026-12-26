//! What the program is told on its command line.

#[cfg(test)]
mod tests;

use std::net::{Ipv4Addr, SocketAddr};
use std::path::PathBuf;

use clap::{Arg, ArgMatches, Command, value_parser};
use sim3x_avionics::sensed::failures::{Failure, PlannedFailure};
use sim3x_beside::{Setup, Terrain, options};

/// Where the simulator listens on its own computer, by the `SimConnect.xml` it comes with.
const SIMCONNECT: SocketAddr = SocketAddr::new(std::net::IpAddr::V4(Ipv4Addr::LOCALHOST), 500);

/// What the program is told on its command line.
#[derive(Debug, Clone, PartialEq)]
pub struct Arguments {
    /// Where the simulator listens for programs that use SimConnect.
    pub simconnect: SocketAddr,
    /// Where devices that show the panel connect.
    pub panel: SocketAddr,
    /// The folder for the unit's memory and its card; the user's own when none is named.
    pub folder: Option<PathBuf>,
    /// Directories with navigation data and charts, the most trusted first; those this
    /// computer has when none is named.
    pub navdata: Vec<PathBuf>,
    /// Where the heights of the ground come from.
    pub terrain: Terrain,
    /// What fails aboard, and when.
    pub failures: Vec<PlannedFailure>,
}

impl Default for Arguments {
    fn default() -> Self {
        Self {
            simconnect: SIMCONNECT,
            panel: Setup::this_computer(),
            folder: None,
            navdata: Vec::new(),
            terrain: Terrain::default(),
            failures: Vec::new(),
        }
    }
}

impl Arguments {
    /// The arguments [`command`] found.
    #[must_use]
    pub fn of(found: &ArgMatches) -> Self {
        let otherwise = Self::default();
        let address = |name, otherwise| found.get_one(name).copied().unwrap_or(otherwise);
        let navdata = found.get_many::<PathBuf>("navdata").unwrap_or_default();
        let failures = found.get_many("fault").unwrap_or_default();
        Self {
            simconnect: address("simconnect", otherwise.simconnect),
            panel: address("panel", otherwise.panel),
            folder: found.get_one::<PathBuf>("folder").cloned(),
            navdata: navdata.cloned().collect(),
            terrain: Terrain::of(found),
            failures: failures.copied().collect(),
        }
    }
}

/// The command line of the program.
#[must_use]
pub fn command() -> Command {
    Command::new("sim3x-msfs-host")
        .about(env!("CARGO_PKG_DESCRIPTION"))
        .arg(
            Arg::new("simconnect")
                .long("simconnect")
                .value_name("ADDRESS")
                .value_parser(value_parser!(SocketAddr))
                .help(format!(
                    "Where the simulator listens, which is in its file SimConnect.xml \
                     [default: {SIMCONNECT}]"
                )),
        )
        .arg(options::panel())
        .arg(options::folder())
        .arg(options::navdata())
        .arg(options::terrain())
        .arg(options::offline())
        .arg(options::fault())
        .after_long_help(format!("What can fail:\n{}", Failure::manual()))
}
