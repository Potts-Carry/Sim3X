//! Whose panel is heard, where, and how loud.

use sim3x_speaker::Speaker;

use super::floor::Floor;
use super::{Loudness, Sound, Stand};
use crate::session::Whose;

fn both(wrote: &str, stand: Stand) -> [f32; 2] {
    let loudness = Loudness::written(wrote, stand).unwrap();
    [Whose::Demonstration, Whose::Simulator].map(|whose| loudness.of(whose))
}

#[test]
fn a_window_is_heard_only_with_its_demonstration_unless_a_person_says_otherwise() {
    assert_eq!(both("", Stand::Window), [1.0, 0.0]);
}

#[test]
fn a_cockpits_display_speaks_for_the_simulator_unless_a_person_says_otherwise() {
    assert_eq!(both("", Stand::Cockpit), [1.0, 1.0]);
}

#[test]
fn what_a_person_says_holds_everywhere() {
    for stand in [Stand::Window, Stand::Cockpit] {
        assert_eq!(both("on", stand), [1.0, 1.0]);
        assert_eq!(both("off", stand), [0.0, 0.0]);
        assert_eq!(both("40", stand), [0.4, 0.4]);
        assert_eq!(both(" 40% ", stand), [0.4, 0.4]);
    }
}

#[test]
fn what_means_nothing_is_not_guessed() {
    for wrote in ["loud", "-10", "150", "NaN", "%"] {
        assert_eq!(Loudness::written(wrote, Stand::Cockpit), None, "{wrote}");
    }
}

fn sound(stand: Stand, wrote: &str, folder: &std::path::Path) -> Sound {
    Sound {
        speaker: Speaker::new(),
        loudness: Loudness::written(wrote, stand).unwrap(),
        floor: Floor::new(stand, folder),
    }
}

#[test]
fn of_two_displays_that_are_both_to_be_heard_the_cockpits_speaks() {
    let folder = tempfile::tempdir().unwrap();
    let mut window = sound(Stand::Window, "on", folder.path());
    let flight = Some(Whose::Simulator);
    assert_eq!(window.loud(flight), 1.0);
    let mut cockpit = sound(Stand::Cockpit, "", folder.path());
    assert_eq!([cockpit.loud(flight), window.loud(flight)], [1.0, 0.0]);
    let demonstration = Some(Whose::Demonstration);
    assert_eq!(window.loud(demonstration), 0.0);
    // The cockpit goes, and its display waits for the next.
    assert_eq!([cockpit.loud(None), window.loud(flight)], [0.0, 1.0]);
    // One that was told to be silent leaves the floor to the window.
    let mut silent = sound(Stand::Cockpit, "off", folder.path());
    assert_eq!([silent.loud(flight), window.loud(flight)], [0.0, 1.0]);
}
