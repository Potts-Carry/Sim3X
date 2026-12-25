//! Reserves the stack a debug build needs on Windows.

use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut cargo = io::stdout().lock();
    writeln!(cargo, "cargo:rerun-if-changed=build.rs")?;
    // The first thread has 8 MiB on macOS and Linux, and on Windows what the program asks for:
    // 1 MiB unless told otherwise, too little for the start of an unoptimized build.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let msvc = std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc");
        let reserve = if msvc { "/STACK:" } else { "-Wl,--stack," };
        writeln!(cargo, "cargo:rustc-link-arg-bins={reserve}8388608")?;
    }
    Ok(())
}
