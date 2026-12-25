//! What is the same on the command line of every program that runs the deck beside a simulator.

#[cfg(test)]
mod tests;

use std::net::{Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::str::FromStr;

use sim_glass_link::DEFAULT_PORT;
use sim3x_avionics::sensed::failures::PlannedFailure;

/// Where the panel is shown, what it keeps, and what it knows.
#[derive(Debug, Clone, PartialEq)]
pub struct Setup {
    /// Where devices that show the panel connect.
    pub panel: SocketAddr,
    /// The folder for the unit's memory and its card.
    pub folder: PathBuf,
    /// Directories with navigation data and charts, the most trusted first; those this
    /// computer has when none is named.
    pub navdata: Vec<PathBuf>,
    /// What fails aboard, and when.
    pub failures: Vec<PlannedFailure>,
}

impl Setup {
    /// Where the devices that show the panel connect, unless told otherwise: from this
    /// computer alone, as nothing guards the link.
    #[must_use]
    pub const fn this_computer() -> SocketAddr {
        SocketAddr::new(std::net::IpAddr::V4(Ipv4Addr::LOCALHOST), DEFAULT_PORT)
    }
}

/// The options that set it.
pub mod options {
    use clap::{Arg, ArgAction, value_parser};

    use super::{DEFAULT_PORT, FromStr, PathBuf, PlannedFailure, Setup, SocketAddr};

    fn option(name: &'static str, value: &'static str) -> Arg {
        Arg::new(name).long(name).value_name(value)
    }

    /// `--panel ADDRESS`, a [`SocketAddr`].
    #[must_use]
    pub fn panel() -> Arg {
        option("panel", "ADDRESS")
            .value_parser(value_parser!(SocketAddr))
            .help(format!(
                "Where the devices that show the panel connect. The default is for this computer \
                 alone; 0.0.0.0:{DEFAULT_PORT} lets a tablet in, and with it anyone on the \
                 network, who can then work the autopilot [default: {}]",
                Setup::this_computer()
            ))
    }

    /// `--folder FOLDER`, a [`PathBuf`].
    #[must_use]
    pub fn folder() -> Arg {
        option("folder", "FOLDER")
            .value_parser(value_parser!(PathBuf))
            .help("The folder for the panel's memory and its card [default: the user's own]")
    }

    /// `--navdata DIRECTORY`, any number of [`PathBuf`].
    #[must_use]
    pub fn navdata() -> Arg {
        option("navdata", "DIRECTORY")
            .value_parser(value_parser!(PathBuf))
            .action(ArgAction::Append)
            .help(
                "A directory with navigation data and charts, the most trusted first \
                 [default: those this computer has]",
            )
    }

    /// `--fault NAME[@SECONDS]`, any number of [`PlannedFailure`].
    #[must_use]
    pub fn fault() -> Arg {
        option("fault", "NAME[@SECONDS]")
            .value_parser(PlannedFailure::from_str)
            .action(ArgAction::Append)
            .help(
                "Something aboard that fails, at once or so many seconds after the avionics \
                 were switched on; may be given again for more",
            )
    }
}
