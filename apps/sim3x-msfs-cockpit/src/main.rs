//! `sim3x-msfs-cockpit FOLDER` writes the package into `FOLDER`, which is best the simulator's
//! `Community` folder. Taking the folder `sim3x-cockpit` out of it again removes all of it.

use std::io::Write as _;
use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut arguments = std::env::args_os().skip(1);
    let (Some(folder), None) = (arguments.next(), arguments.next()) else {
        writeln!(
            std::io::stderr(),
            "usage: sim3x-msfs-cockpit FOLDER\nFOLDER is the simulator's Community folder"
        )
        .ok();
        return ExitCode::from(2);
    };
    let folder = PathBuf::from(folder);
    match sim3x_msfs_cockpit::write_into(&folder) {
        Ok(package) => {
            writeln!(std::io::stdout(), "written: {}", package.display()).ok();
            for other in sim3x_msfs_cockpit::naming(&folder) {
                writeln!(
                    std::io::stdout(),
                    "warning: the package {other} has to do with the same display. If the panel \
                     does not come or looks wrong, try it without that one"
                )
                .ok();
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            writeln!(std::io::stderr(), "{error}").ok();
            ExitCode::FAILURE
        }
    }
}
