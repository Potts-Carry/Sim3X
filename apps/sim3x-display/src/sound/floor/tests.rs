//! Two displays on one computer.

use super::{Floor, Stand};

#[test]
fn the_window_is_silent_for_as_long_as_the_cockpit_speaks() {
    let folder = tempfile::tempdir().unwrap();
    let mut window = Floor::new(Stand::Window, folder.path());
    assert!(window.is_ours(true), "it is alone");
    // The cockpit's display comes later.
    let mut cockpit = Floor::new(Stand::Cockpit, folder.path());
    assert!(!cockpit.is_ours(false));
    assert!(window.is_ours(true), "the other says nothing");
    for _ in 0..3 {
        assert!(cockpit.is_ours(true));
        assert!(!window.is_ours(true));
    }
    // One that is started now finds it taken too.
    let mut another = Floor::new(Stand::Window, folder.path());
    assert!(!another.is_ours(true));
    assert!(!cockpit.is_ours(false));
    assert!(window.is_ours(true) && another.is_ours(true));
    assert!(cockpit.is_ours(true));
    assert!(!window.is_ours(true));
    // As when its program ends or is killed.
    drop(cockpit);
    assert!(window.is_ours(true));
}

#[test]
fn a_window_that_wants_nothing_takes_nothing() {
    let folder = tempfile::tempdir().unwrap();
    let mut window = Floor::new(Stand::Window, folder.path());
    assert!(!window.is_ours(false));
    let mut cockpit = Floor::new(Stand::Cockpit, folder.path());
    assert!(cockpit.is_ours(true));
    assert!(!window.is_ours(true), "the cockpit has it");
}

#[test]
fn a_display_without_a_folder_is_heard_all_the_same() {
    let folder = tempfile::tempdir().unwrap();
    let nowhere = folder.path().join("none");
    for stand in [Stand::Window, Stand::Cockpit] {
        let mut floor = Floor::new(stand, &nowhere);
        assert!(floor.is_ours(true) && !floor.is_ours(false));
    }
}
