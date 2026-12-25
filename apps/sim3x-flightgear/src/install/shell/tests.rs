//! A command on every system, whichever this one is.

use super::*;

fn line(shell: Shell, words: [&str; 3]) -> String {
    shell.line(&words.map(str::to_owned))
}

#[test]
fn a_posix_shell_is_given_a_line_for_every_word() {
    let command = line(
        Shell::Posix,
        ["fgfs", "--data=/a b/it's", "--generic=in,50"],
    );
    let expected = "fgfs \\\n  '--data=/a b/it'\\''s' \\\n  --generic=in,50";
    assert_eq!(command, expected);
}

#[test]
fn windows_is_given_one_line_that_both_its_shells_read() {
    let words = ["fgfs", r"--data=C:\a b\it's", "--generic=in,50"];
    let command = line(Shell::Windows, words);
    let expected = r#"fgfs "--data=C:\a b\it's" "--generic=in,50""#;
    assert_eq!(command, expected);
    let plain = line(
        Shell::Windows,
        ["fgfs", r"--data=C:\fg", "--aircraft=c172p"],
    );
    assert_eq!(plain, r"fgfs --data=C:\fg --aircraft=c172p");
}
