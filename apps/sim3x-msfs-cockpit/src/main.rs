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
    match sim3x_msfs_cockpit::write_into(&PathBuf::from(folder)) {
        Ok(package) => {
            writeln!(std::io::stdout(), "written: {}", package.display()).ok();
            ExitCode::SUCCESS
        }
        Err(error) => {
            writeln!(std::io::stderr(), "{error}").ok();
            ExitCode::FAILURE
        }
    }
}
