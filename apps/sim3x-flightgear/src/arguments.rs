//! What the program is told on its command line.

#[cfg(test)]
mod tests;

use std::net::{Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::str::FromStr;

use clap::builder::ValueParser;
use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use sim_glass_link::DEFAULT_PORT;
use sim3x_avionics::sensed::failures::{Failure, PlannedFailure};

/// Where FlightGear's records come, unless told otherwise: from this computer alone.
const RECORDS: SocketAddr = own(46_430);
const SERVOS_PORT: u16 = 46_431;
const SETTINGS_PORT: u16 = 46_432;

const fn own(port: u16) -> SocketAddr {
    SocketAddr::new(std::net::IpAddr::V4(Ipv4Addr::LOCALHOST), port)
}

/// What the program is told on its command line.
#[derive(Debug, Clone, PartialEq)]
pub struct Arguments {
    /// Where FlightGear's records come in.
    pub records: SocketAddr,
    /// The port at FlightGear's end for the controls the servos move.
    pub servos_port: u16,
    /// The port at FlightGear's end for the radios, the transponder and the altimeter.
    pub settings_port: u16,
    /// Where devices that show the panel connect.
    pub panel: SocketAddr,
    /// The folder for the unit's memory and its card; the user's own when none is named.
    pub folder: Option<PathBuf>,
    /// Directories with navigation data and charts, the most trusted first; those this
    /// computer has when none is named.
    pub navdata: Vec<PathBuf>,
    /// The folder to write FlightGear's files into, instead of running.
    pub install: Option<PathBuf>,
    /// What fails aboard, and when.
    pub failures: Vec<PlannedFailure>,
}

impl Default for Arguments {
    fn default() -> Self {
        Self {
            records: RECORDS,
            servos_port: SERVOS_PORT,
            settings_port: SETTINGS_PORT,
            panel: SocketAddr::new(Ipv4Addr::UNSPECIFIED.into(), DEFAULT_PORT),
            folder: None,
            navdata: Vec::new(),
            install: None,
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
        let port = |name, otherwise| found.get_one(name).copied().unwrap_or(otherwise);
        let folder = |name| found.get_one::<PathBuf>(name).cloned();
        let navdata = found.get_many::<PathBuf>("navdata").unwrap_or_default();
        let failures = found.get_many("fault").unwrap_or_default();
        Self {
            records: address("records", otherwise.records),
            servos_port: port("servos-port", otherwise.servos_port),
            settings_port: port("settings-port", otherwise.settings_port),
            panel: address("panel", otherwise.panel),
            folder: folder("folder"),
            navdata: navdata.cloned().collect(),
            install: folder("write-protocol"),
            failures: failures.copied().collect(),
        }
    }
}

/// The command line of the program.
#[must_use]
pub fn command() -> Command {
    let otherwise = Arguments::default();
    let option = |name: &'static str, value: &'static str, parser: ValueParser| {
        Arg::new(name)
            .long(name)
            .value_name(value)
            .value_parser(parser)
    };
    let address = || ValueParser::from(value_parser!(SocketAddr));
    let folder = || value_parser!(PathBuf);
    let port = || ValueParser::from(value_parser!(u16).range(1..));
    Command::new("sim3x-flightgear-host")
        .about(env!("CARGO_PKG_DESCRIPTION"))
        .arg(option("records", "ADDRESS", address()).help(format!(
            "Where FlightGear's records come in [default: {}]",
            otherwise.records
        )))
        .arg(option("servos-port", "PORT", port()).help(format!(
            "FlightGear's port for the controls the autopilot moves [default: {}]",
            otherwise.servos_port
        )))
        .arg(option("settings-port", "PORT", port()).help(format!(
            "FlightGear's port for the radios, the transponder and the altimeter setting \
             [default: {}]",
            otherwise.settings_port
        )))
        .arg(option("panel", "ADDRESS", address()).help(format!(
            "Where the devices that show the panel connect [default: {}]",
            otherwise.panel
        )))
        .arg(
            option("folder", "FOLDER", folder())
                .help("The folder for the panel's memory and its card [default: the user's own]"),
        )
        .arg(
            option("navdata", "DIRECTORY", folder())
                .action(ArgAction::Append)
                .help(
                    "A directory with navigation data and charts, the most trusted first \
                     [default: those this computer has]",
                ),
        )
        .arg(option("write-protocol", "FOLDER", folder()).help(
            "Write the files that tell FlightGear what to send and to take into the folder \
             Protocol of FOLDER, say how to start FlightGear with them, and stop",
        ))
        .arg(
            option(
                "fault",
                "NAME[@SECONDS]",
                ValueParser::new(PlannedFailure::from_str),
            )
            .action(ArgAction::Append)
            .help(
                "Something aboard that fails, at once or so many seconds after the avionics \
                 were switched on; may be given again for more",
            ),
        )
        .after_long_help(format!("What can fail:\n{}", Failure::manual()))
}
