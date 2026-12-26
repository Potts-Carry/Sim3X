//! What the program is told on its command line.

#[cfg(all(test, not(target_os = "ios")))]
mod tests;

use std::net::SocketAddr;

use sim3x_avionics::sensed::failures::PlannedFailure;

/// What the program is told on its command line.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Arguments {
    /// What fails in the demonstration, and when. With any, the demonstration begins at
    /// once.
    pub failures: Vec<PlannedFailure>,
    /// The demonstration is flown in an aircraft with the emergency glide, and begins at
    /// once.
    pub emergency_glide: bool,
    /// Where a simulator's plugin finds the panel, which is then drawn for the screen in that
    /// cockpit and not in a window.
    pub cockpit: Option<SocketAddr>,
    /// The simulator to call at this start, in place of the one used last.
    pub simulator: Option<SocketAddr>,
    /// The page of an instrument in that cockpit is sent only parts that hide all under them.
    pub opaque: bool,
}

impl Arguments {
    /// Whether they are about the demonstration, which then begins at once.
    #[must_use]
    pub const fn demonstrate(&self) -> bool {
        self.emergency_glide || !self.failures.is_empty()
    }
}

#[cfg(not(target_os = "ios"))]
mod line {
    use std::net::{AddrParseError, IpAddr, SocketAddr};
    use std::str::FromStr;

    use clap::builder::ValueParser;
    use clap::{Arg, ArgAction, ArgMatches, Command};
    use sim_glass_link::DEFAULT_PORT;
    use sim3x_avionics::sensed::failures::{Failure, PlannedFailure};

    use super::Arguments;

    /// Where the plugins look: [`sim3x_cockpit::DEFAULT_PORT`].
    const COCKPIT: &str = "127.0.0.1:46430";

    impl Arguments {
        /// The arguments [`command`] found.
        #[must_use]
        pub fn of(found: &ArgMatches) -> Self {
            let failures = found.get_many("fault").unwrap_or_default();
            Self {
                failures: failures.copied().collect(),
                emergency_glide: found.get_flag("emergency-glide"),
                cockpit: found.get_one("cockpit").copied(),
                simulator: found.get_one("simulator").copied(),
                opaque: found.get_flag("opaque"),
            }
        }
    }

    /// Reads the address of a simulator, whose port may be left out.
    fn simulator(written: &str) -> Result<SocketAddr, AddrParseError> {
        written.parse().or_else(|_| {
            let ip: IpAddr = written.parse()?;
            Ok(SocketAddr::new(ip, DEFAULT_PORT))
        })
    }

    /// The command line of the program.
    #[must_use]
    pub fn command() -> Command {
        let fault = Arg::new("fault")
            .long("fault")
            .value_name("NAME[@SECONDS]")
            .value_parser(ValueParser::new(PlannedFailure::from_str))
            .action(ArgAction::Append)
            .help(
                "Fly the demonstration, and have something aboard fail in it, at once or after \
                 so many seconds; may be given again for more",
            );
        let glide = Arg::new("emergency-glide")
            .long("emergency-glide")
            .action(ArgAction::SetTrue)
            .help(
                "Fly the demonstration in an aircraft whose external navigator can steer a \
                 glide without the engine, with a switch that asks for it",
            );
        let cockpit = Arg::new("cockpit")
            .long("cockpit")
            .value_name("IP:PORT")
            .num_args(0..=1)
            .default_missing_value(COCKPIT)
            .value_parser(ValueParser::new(SocketAddr::from_str))
            .help(format!(
                "Open no window, but show the panel on a screen inside a simulator's cockpit, \
                 whose plugin finds it at this address of this computer, {COCKPIT} unless \
                 another is given"
            ));
        let opaque = Arg::new("opaque")
            .long("opaque")
            .action(ArgAction::SetTrue)
            .requires("cockpit")
            .help(
                "With --cockpit, send a simulator's page larger parts of the picture that hide \
                 all under them, if it draws the smaller ones wrongly",
            );
        let simulator = Arg::new("simulator")
            .long("simulator")
            .value_name("IP[:PORT]")
            .value_parser(ValueParser::new(simulator))
            .conflicts_with_all(["fault", "emergency-glide"])
            .help(
                "Show the avionics of the simulator at this address, and wait for it if it does \
                 not answer, in place of the one used last or any on the network; the next \
                 start does not remember it",
            );
        Command::new("sim3x-display")
            .about(env!("CARGO_PKG_DESCRIPTION"))
            .args([fault, glide, simulator, cockpit, opaque])
            .after_long_help(format!("What can fail:\n{}", Failure::manual()))
    }
}

#[cfg(not(target_os = "ios"))]
pub use line::command;
