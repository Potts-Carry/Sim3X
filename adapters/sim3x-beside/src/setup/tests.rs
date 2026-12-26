//! Who can reach the panel.

use clap::Command;

use super::*;

fn told(words: &[&str]) -> Option<SocketAddr> {
    let command = Command::new("host").arg(options::panel());
    let words = std::iter::once(&"host").chain(words);
    let found = command.try_get_matches_from(words).unwrap();
    found.get_one("panel").copied()
}

#[test]
fn only_this_computer_reaches_the_panel_unless_a_person_opens_it() {
    let own = Setup::this_computer();
    assert!(own.ip().is_loopback(), "{own}");
    assert_eq!(own.port(), DEFAULT_PORT);
    assert_eq!(told(&[]), None);
    let network = told(&["--panel", "0.0.0.0:46420"]).unwrap();
    assert!(network.ip().is_unspecified(), "{network}");
}

#[test]
fn the_help_says_how_to_let_a_tablet_in_and_what_that_costs() {
    let help = options::panel().get_help().unwrap().to_string();
    for said in ["0.0.0.0:46420", "autopilot", "[default: 127.0.0.1:46420]"] {
        assert!(help.contains(said), "{help}");
    }
}
