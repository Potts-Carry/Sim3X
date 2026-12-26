//! What the walk is told on its command line.

use std::path::PathBuf;

use clap::{Arg, ArgAction, ArgGroup, ArgMatches, Command, value_parser};

/// Presses after which a walk ends, unless it is told otherwise.
const MOST: usize = 40_000;

/// What the walk is told on its command line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WalkArguments {
    /// Goes through the pages.
    Walk {
        /// The folder the tables and the pictures go to.
        out: PathBuf,
        /// The address of the simulator, or none for the demonstration.
        host: Option<String>,
        /// A picture of each place is drawn.
        pictures: bool,
        /// The most that is pressed.
        most: usize,
    },
    /// Tells how the second table differs from the first.
    Compare([PathBuf; 2]),
    /// Gives a simulator the settings a walk found.
    PutBack {
        /// The address of the simulator.
        host: String,
        /// The file with the settings.
        settings: PathBuf,
    },
}

impl WalkArguments {
    /// The arguments [`walk_command`] found, or none if they name nothing to do.
    #[must_use]
    pub fn of(found: &ArgMatches) -> Option<Self> {
        let host = found.get_one::<String>("host").cloned();
        if let Some(mut tables) = found.get_many::<PathBuf>("compare") {
            return Some(Self::Compare([
                tables.next()?.clone(),
                tables.next()?.clone(),
            ]));
        }
        if let Some(settings) = found.get_one::<PathBuf>("put-back") {
            let (host, settings) = (host?, settings.clone());
            return Some(Self::PutBack { host, settings });
        }
        Some(Self::Walk {
            out: found.get_one::<PathBuf>("out")?.clone(),
            host,
            pictures: found.get_flag("pictures"),
            most: found.get_one("most").copied().unwrap_or(MOST),
        })
    }
}

/// The command line of the walk.
#[must_use]
pub fn walk_command() -> Command {
    let path = |name: &'static str| {
        Arg::new(name)
            .long(name)
            .value_parser(value_parser!(PathBuf))
    };
    let flag = |name: &'static str| Arg::new(name).long(name).action(ArgAction::SetTrue);
    let out = path("out").value_name("FOLDER").help(
        "Walk, and write presses.tsv and places.tsv to this folder. A simulator's navigation \
         data and charts are fetched into it too",
    );
    let host = Arg::new("host")
        .long("host")
        .value_name("IP[:PORT]")
        .requires("disturb")
        .help("Walk in the simulator at this address, not in the demonstration");
    let disturb = flag("disturb").requires("host").help(
        "Yes, the simulator may be disturbed: settings, the bugs and the altimeter change for a \
         moment and are put back. The aircraft must be parked",
    );
    let pictures = flag("pictures")
        .help("Draw a picture of each place, with its maps left black. This needs a graphics card");
    let most = Arg::new("most")
        .long("most")
        .value_name("PRESSES")
        .value_parser(value_parser!(usize))
        .help(format!("End after so many presses, {MOST} unless given"));
    let compare = path("compare")
        .value_names(["OLD", "NEW"])
        .num_args(2)
        .help(
            "Tell how two tables differ. A table with the columns place, gesture and name alone, \
         such as a list of demands, is compared by what is there",
        );
    let put_back = path("put-back")
        .value_name("FILE")
        .requires("host")
        .help("Give the simulator the settings a walk that broke off had found: settings.before");
    Command::new("sim3x-walk")
        .about(
            "Goes through every page and window of the Sim3X display by itself and writes down \
             what each button and knob does",
        )
        .args([out, host, disturb, pictures, most, compare, put_back])
        .group(
            ArgGroup::new("work")
                .args(["out", "compare", "put-back"])
                .required(true),
        )
}
