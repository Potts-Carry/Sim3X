//! Where the folders are on every system, whichever this one is.

use super::*;

#[test]
fn a_home_has_a_library() {
    let places = Places::at_home(Path::new("/home"));
    let memory = Path::new("/home/Library/Application Support/Sim3X Display");
    assert_eq!(places.memory, memory);
    let tiles = Path::new("/home/Library/Caches/Sim3X Display/tiles");
    assert_eq!(places.tiles, tiles);
}

#[test]
fn windows_has_one_folder_for_both() {
    let places = Places::on_windows(Path::new("/data"));
    assert_eq!(places.memory, Path::new("/data/Sim3X Display"));
    assert_eq!(places.tiles, Path::new("/data/Sim3X Display/tiles"));
}

#[test]
fn what_is_remembered_outlasts_the_temporary_files_on_windows() {
    let data = std::env::var_os("LOCALAPPDATA").filter(|_| cfg!(windows));
    if let Some(data) = data {
        assert_eq!(Places::of_user(), Places::on_windows(Path::new(&data)));
    }
}
