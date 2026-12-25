//! What the user is told to start FlightGear with.

use super::*;

#[test]
fn a_folder_with_a_space_stays_one_word() {
    let command = command_line(Path::new("/Users/a b/its"), &Arguments::default());
    let folder = std::path::absolute("/Users/a b/its").unwrap();
    let word = format!("--data={}", folder.display());
    let quoted = [format!("'{word}'"), format!("\"{word}\"")];
    assert!(
        quoted.iter().any(|word| command.contains(word)),
        "{command}"
    );
}

#[test]
fn on_one_computer_nobody_else_can_reach_the_controls() {
    let command = command_line(Path::new("/fg"), &Arguments::default());
    assert_eq!(command.matches(",127.0.0.1,").count(), 3, "{command}");
}

#[test]
fn from_another_computer_flightgear_is_told_where_this_one_is() {
    let arguments = Arguments {
        records: "192.168.1.5:7001".parse().unwrap(),
        ..Arguments::default()
    };
    let command = command_line(Path::new("/fg"), &arguments);
    assert!(command.contains("socket,out,50,192.168.1.5,7001,udp,sim3x-out"));
    assert!(command.contains("socket,in,50,0.0.0.0,46431,udp,sim3x-servos"));
}

#[test]
fn a_folder_that_cannot_be_written_is_named() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("file");
    std::fs::write(&file, "").unwrap();
    let error = install_blocking(&file).unwrap_err().to_string();
    assert!(error.contains("Protocol"), "{error}");
}
