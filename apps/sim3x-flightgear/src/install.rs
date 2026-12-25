//! FlightGear's part: the files that tell it what to send and to take, and its command line.

#[cfg(test)]
mod tests;

use std::net::SocketAddr;
use std::path::Path;

use sim3x_flightgear::definitions;
use tracing::info;

use crate::{Arguments, HostError};

/// How often FlightGear is to send a record and to look for the controls, a second. It does
/// so once a frame when it draws fewer.
const OFTEN: u32 = 50;
/// How often it is to look for the settings, a second.
const AT_TIMES: u32 = 10;

/// Writes the files FlightGear needs into the folder `Protocol` of `folder`, where it finds
/// them when `folder` is named with `--data`.
///
/// # Errors
///
/// When the folder or a file cannot be written.
pub fn install_blocking(folder: &Path) -> Result<(), HostError> {
    let folder = folder.join("Protocol");
    let failed = |path: &Path| {
        let path = path.to_owned();
        move |source| HostError::Install { path, source }
    };
    std::fs::create_dir_all(&folder).map_err(failed(&folder))?;
    for definition in definitions() {
        let path = folder.join(definition.name);
        std::fs::write(&path, &definition.text).map_err(failed(&path))?;
        info!(path = %path.display(), "written for FlightGear");
    }
    Ok(())
}

/// The command that starts FlightGear with the files in `folder`, talking to a host with
/// `arguments`.
#[must_use]
pub fn command_line(folder: &Path, arguments: &Arguments) -> String {
    let folder = std::path::absolute(folder).unwrap_or_else(|_| folder.to_owned());
    let [out, servos, settings] = definitions().map(|definition| {
        let name = definition.name;
        name.strip_suffix(".xml").unwrap_or(name).to_owned()
    });
    let (own, theirs) = ends(arguments.records);
    let words = [
        "fgfs".to_owned(),
        quoted(&format!("--data={}", folder.display())),
        "--aircraft=c172p".to_owned(),
        format!(
            "--generic=socket,out,{OFTEN},{own},{},udp,{out}",
            arguments.records.port()
        ),
        format!(
            "--generic=socket,in,{OFTEN},{theirs},{},udp,{servos}",
            arguments.servos_port
        ),
        format!(
            "--generic=socket,in,{AT_TIMES},{theirs},{},udp,{settings}",
            arguments.settings_port
        ),
    ];
    words.join(" \\\n  ")
}

/// Where FlightGear finds this program, which listens on `records`, and where it is to
/// listen itself. On one computer nobody else can reach either.
fn ends(records: SocketAddr) -> (String, &'static str) {
    if records.ip().is_loopback() {
        (records.ip().to_string(), "127.0.0.1")
    } else if records.ip().is_unspecified() {
        ("ADDRESS-OF-THIS-COMPUTER".to_owned(), "0.0.0.0")
    } else {
        (records.ip().to_string(), "0.0.0.0")
    }
}

/// `word` as a shell takes it for one word.
fn quoted(word: &str) -> String {
    let plain = |letter: char| letter.is_ascii_alphanumeric() || "/._-+=:,@".contains(letter);
    if word.chars().all(plain) {
        word.to_owned()
    } else {
        format!("'{}'", word.replace('\'', r"'\''"))
    }
}
