//! The command line.

use super::*;

fn read(words: &[&str]) -> Arguments {
    let words = std::iter::once(&"sim3x-msfs-host").chain(words);
    Arguments::of(&command().try_get_matches_from(words).unwrap())
}

#[test]
fn nothing_has_to_be_said() {
    let arguments = read(&[]);
    assert_eq!(arguments, Arguments::default());
    assert_eq!(arguments.simconnect.to_string(), "127.0.0.1:500");
    assert_eq!(arguments.panel.to_string(), "127.0.0.1:46420");
}

#[test]
fn everything_can_be_said() {
    let arguments = read(&[
        "--simconnect=192.168.1.20:5001",
        "--panel=127.0.0.1:7000",
        "--folder=unit",
        "--navdata=a",
        "--navdata=b",
        "--fault=attitude@30",
    ]);
    assert_eq!(arguments.simconnect.to_string(), "192.168.1.20:5001");
    assert_eq!(arguments.panel.to_string(), "127.0.0.1:7000");
    assert_eq!(arguments.folder, Some(PathBuf::from("unit")));
    assert_eq!(arguments.navdata, ["a", "b"].map(PathBuf::from));
    assert_eq!(arguments.failures.len(), 1);
    assert!(
        command()
            .try_get_matches_from(["host", "--simconnect=pipe"])
            .is_err()
    );
}
