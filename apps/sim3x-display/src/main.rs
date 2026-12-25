//! Runs the Sim3X display.

#[cfg(not(target_arch = "wasm32"))]
use sim3x_display::{Arguments, DisplayError, run};

#[cfg(not(target_arch = "wasm32"))]
fn main() -> Result<(), DisplayError> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::new(
            "info,wgpu_hal=error,maplibre=warn",
        ))
        .init();
    run(&arguments())
}

#[cfg(not(any(target_arch = "wasm32", target_os = "ios")))]
fn arguments() -> Arguments {
    Arguments::of(&sim3x_display::command().get_matches())
}

/// A tablet has no command line.
#[cfg(target_os = "ios")]
fn arguments() -> Arguments {
    Arguments::default()
}

#[cfg(target_arch = "wasm32")]
fn main() {}
