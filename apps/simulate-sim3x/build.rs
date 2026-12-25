//! Reserves the stack a debug build needs in a browser and on Windows.

use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut cargo = io::stdout().lock();
    writeln!(cargo, "cargo:rerun-if-changed=build.rs")?;
    // Unoptimized, the simulator's start holds several copies of the flight and the maps at
    // once, for which the linker's default of 1 MiB is too little.
    if std::env::var("TARGET").as_deref() == Ok("wasm32-unknown-unknown")
        && std::env::var("OPT_LEVEL").as_deref() == Ok("0")
    {
        writeln!(cargo, "cargo:rustc-link-arg-bins=-zstack-size=8388608")?;
    }
    // The first thread has 8 MiB on macOS and Linux, and on Windows what the program asks for.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let msvc = std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc");
        let reserve = if msvc { "/STACK:" } else { "-Wl,--stack," };
        writeln!(cargo, "cargo:rustc-link-arg-bins={reserve}8388608")?;
    }
    Ok(())
}
