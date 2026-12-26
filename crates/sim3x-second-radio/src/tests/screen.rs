extern crate std;

use std::vec::Vec;

use super::*;

fn width(area: Area) -> u16 {
    area.right - area.left
}

/// Whether both have a point in common.
fn overlap(one: Area, other: Area) -> bool {
    one.left < other.right
        && other.left < one.right
        && one.top < other.bottom
        && other.top < one.bottom
}

// RSC-001, RSC-002
#[test]
fn the_screen_is_a_wide_strip() {
    assert_eq!(
        [SCREEN.left, SCREEN.top, SCREEN.right, SCREEN.bottom],
        [0, 0, 480, 124]
    );
    let [height, width] = FRONT_IN;
    assert!(height < SCREEN_DIAGONAL_IN && SCREEN_DIAGONAL_IN < width);
}

// RSC-003, RSC-004, RSC-005
#[test]
fn at_home_soft_keys_speech_and_navigation_stand_side_by_side_above_the_bar() {
    let home = Layout::of(false);
    let nav = home.nav_active.unwrap();
    assert_eq!(
        home.soft_keys.map(|key| [key.left, key.right]),
        [[0, 58]; 2]
    );
    assert_eq!([home.com_active.left, home.com_active.right], [60, 268]);
    assert_eq!([nav.left, nav.right], [275, 480]);
    assert_eq!(home.com_active.bottom, home.com_standby.top);
    assert_eq!(home.nav_lower.unwrap().top, nav.bottom);
    assert_eq!([home.bar.top, home.bar.bottom], [103, 124]);
    assert_eq!(home.com_standby.bottom, home.bar.top);
    assert_eq!(home.page, None);
}

// RSC-006
#[test]
fn an_open_page_takes_the_right_and_the_place_of_navigation() {
    let open = Layout::of(true);
    assert_eq!(width(open.page.unwrap()), 256);
    assert_eq!(open.page.unwrap().right, 480);
    assert!(width(open.com_active) < width(Layout::of(false).com_active));
    assert_eq!((open.nav_active, open.nav_lower), (None, None));
    let mut bench = Bench::new();
    bench.press(Key::Menu).unwrap();
    assert!(matches!(bench.view().side, Side::Page(PageView::Menu(_))));
}

#[test]
fn nothing_on_the_screen_lies_over_anything_else() {
    for layout in [Layout::of(false), Layout::of(true)] {
        let [upper, lower] = layout.soft_keys;
        let parts = [
            Some(upper),
            Some(lower),
            Some(layout.com_active),
            Some(layout.com_standby),
            layout.nav_active,
            layout.nav_lower,
            layout.page,
            Some(layout.bar),
        ];
        let parts: Vec<Area> = parts.into_iter().flatten().collect();
        for (n, one) in parts.iter().enumerate() {
            assert!(one.right <= SCREEN.right && one.bottom <= SCREEN.bottom);
            for other in &parts[n + 1..] {
                assert!(!overlap(*one, *other), "{one:?} {other:?}");
            }
        }
    }
}

// RSC-008, RSC-016
#[test]
fn a_failed_radio_for_speech_is_crossed_in_red_and_the_other_is_not() {
    let mut bench = Bench::new();
    assert_eq!(bench.view().com.cross, None);
    bench.inputs.com_failed = true;
    bench.wait(STEP_S);
    assert_eq!(bench.view().com.cross, Some(Ink::Red));
    assert_eq!(bench.nav_view().cross, None);
    bench.inputs.com_failed = false;
    bench.wait(STEP_S);
    assert_eq!(bench.view().com.cross, None);
}

// RSC-008, RSC-017
#[test]
fn a_failed_receiver_for_navigation_is_crossed_in_red_and_the_other_is_not() {
    let mut bench = Bench::new();
    assert_eq!(bench.nav_view().cross, None);
    bench.inputs.nav_failed = true;
    bench.wait(STEP_S);
    assert_eq!(bench.nav_view().cross, Some(Ink::Red));
    assert_eq!(bench.view().com.cross, None);
}

// RSC-009
#[test]
fn both_active_frequencies_are_green() {
    let bench = Bench::new();
    let green = |khz| Lit {
        value: com(khz),
        ink: Ink::Green,
    };
    assert_eq!(bench.view().com.active, green(119_100));
    let active = bench.nav_view().active;
    assert_eq!((active.value, active.ink), (nav(117_400), Ink::Green));
}

// RSC-013, RSC-014, RKN-023
#[test]
fn the_standby_that_has_the_knob_is_cyan_in_a_frame_and_the_other_is_white() {
    let mut bench = Bench::new();
    let looks = |bench: &Bench| {
        let com = bench.view().com.standby;
        let Lower::Standby { window: nav, .. } = bench.nav_view().lower else {
            panic!("no standby");
        };
        [(com.channel.ink, com.look), (nav.channel.ink, nav.look)]
    };
    let selected = (Ink::Cyan, Look::Framed);
    let waiting = (Ink::White, Look::Plain);
    assert_eq!(looks(&bench), [selected, waiting]);
    bench.press(Key::DoubleKnob).unwrap();
    assert_eq!(looks(&bench), [waiting, selected]);
}

// RSC-011, RKN-016
#[test]
fn an_open_page_takes_the_knob_from_the_standby() {
    let mut bench = Bench::new();
    bench.press(Key::Menu).unwrap();
    let standby = bench.view().com.standby;
    assert_eq!(
        (standby.channel.ink, standby.look),
        (Ink::White, Look::Plain)
    );
}
