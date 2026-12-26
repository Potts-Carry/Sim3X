//! The command line.

use super::*;

fn read(words: &[&str]) -> Arguments {
    let words = std::iter::once(&"sim3x-xplane-host").chain(words);
    Arguments::of(&command().try_get_matches_from(words).unwrap())
}

#[test]
fn both_ends_are_this_computer_unless_a_person_says_otherwise() {
    let arguments = read(&[]);
    assert_eq!(arguments, Arguments::default());
    assert_eq!(arguments.xplane.to_string(), "127.0.0.1:49000");
    assert_eq!(arguments.air.to_string(), "127.0.0.1:46431");
    assert_eq!(arguments.panel.to_string(), "127.0.0.1:46420");
    let arguments = read(&["--panel=0.0.0.0:46420"]);
    assert_eq!(arguments.panel.to_string(), "0.0.0.0:46420");
}
