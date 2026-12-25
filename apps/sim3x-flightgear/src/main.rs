//! Runs the Sim3X flight deck beside FlightGear.

use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use sim3x_flightgear_host::{Arguments, Host, HostError, command, command_line, install_blocking};
use tracing::{error, info};
use tracing_subscriber::EnvFilter;

fn main() -> ExitCode {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_env_filter(filter)
        .init();
    match run_blocking(&Arguments::of(&command().get_matches())) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            let error = &error as &dyn std::error::Error;
            error!(error, "the flight deck is not running");
            ExitCode::FAILURE
        }
    }
}

fn run_blocking(arguments: &Arguments) -> Result<(), HostError> {
    if let Some(folder) = &arguments.install {
        install_blocking(folder)?;
        info!("start FlightGear with\n{}", command_line(folder, arguments));
        return Ok(());
    }
    let stop = Arc::new(AtomicBool::new(false));
    for signal in [signal_hook::consts::SIGINT, signal_hook::consts::SIGTERM] {
        signal_hook::flag::register(signal, Arc::clone(&stop)).map_err(HostError::Signal)?;
    }
    Host::open_blocking(arguments)?.run_blocking(&stop)
}
