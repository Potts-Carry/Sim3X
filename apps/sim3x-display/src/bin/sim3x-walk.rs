//! Walks through every page and window of the Sim3X display by itself.

#[cfg(not(any(target_arch = "wasm32", target_os = "ios")))]
use sim3x_display::{WalkArguments, WalkError, walk_blocking, walk_command};

#[cfg(not(any(target_arch = "wasm32", target_os = "ios")))]
fn main() -> Result<(), WalkError> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::new("info,wgpu_hal=error"))
        .init();
    // The command line has asked for one of them already.
    WalkArguments::of(&walk_command().get_matches())
        .as_ref()
        .map_or(Ok(()), walk_blocking)
}

/// A tablet and a web page have no command line.
#[cfg(any(target_arch = "wasm32", target_os = "ios"))]
fn main() {}
