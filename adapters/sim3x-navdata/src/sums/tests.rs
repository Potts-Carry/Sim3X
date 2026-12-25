use super::*;
use crate::fixtures::Directory;

/// The published example of the sum: that of `abc`.
const ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

#[test]
fn a_file_is_refused_when_the_sum_beside_it_is_another() {
    let folder = Directory::new("sums");
    folder.write("a.bin", b"abc");
    let check = || check_blocking(&folder.0, "a.bin");
    assert!(check().is_ok(), "nothing is said of it");
    for sum in [
        format!("{ABC}  a.bin\n"),
        ABC.to_owned(),
        ABC.to_uppercase(),
    ] {
        folder.write("a.bin.sha256", sum.as_bytes());
        assert!(check().is_ok(), "{sum}");
    }
    for sum in ["", "no sum", &ABC[1..]] {
        folder.write("a.bin.sha256", sum.as_bytes());
        assert!(matches!(check(), Err(NavDataError::Sum { .. })), "{sum}");
    }
    folder.write("a.bin.sha256", ABC.as_bytes());
    folder.write("a.bin", b"ab");
    let error = check().expect_err("it is cut off");
    assert!(error.to_string().contains("a.bin"), "{error}");
}
