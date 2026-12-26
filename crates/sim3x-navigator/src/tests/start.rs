use super::*;

fn databases_page(bench: &Bench) -> DatabasesView {
    match bench.page() {
        PageView::Databases(view) => view,
        other => panic!("{other:?}"),
    }
}

fn self_test(bench: &Bench) -> SelfTestView {
    match bench.page() {
        PageView::SelfTest(view) => view,
        other => panic!("{other:?}"),
    }
}

// NPW-004, NPW-005, NPW-011, NPW-026
#[test]
fn a_touch_and_two_times_continue_lead_through_the_start_pages_to_home() {
    let mut bench = Bench::starting(Memory::new(), None);
    let refused = Err(Refused::KeyInhibited);
    assert_eq!(bench.touch(Touch::Continue), refused);
    bench.touch(Touch::Anywhere).unwrap();
    databases_page(&bench);
    assert_eq!(bench.view().right, Right::Continue);
    assert_eq!(bench.touch(Touch::Anywhere), refused);
    bench.touch(Touch::Continue).unwrap();
    self_test(&bench);
    assert!(!bench.unit.is_started());
    bench.touch(Touch::Continue).unwrap();
    assert!(bench.is_home());
    assert!(bench.unit.is_started());
    assert_eq!(bench.touch(Touch::Continue), refused);
}

// NPW-007, NPW-008
#[test]
fn the_second_page_shows_the_versions_of_the_setup() {
    let mut bench = Bench::starting(Memory::new(), None);
    bench.touch(Touch::Anywhere).unwrap();
    let page = databases_page(&bench);
    assert_eq!([page.software, page.receiver_software], ["6.73", "5.2"]);
}

#[test]
fn the_start_pages_have_no_way_back_and_no_messages_and_home_does_nothing_there() {
    let mut bench = Bench::testing();
    bench.inputs.faults.fan = true;
    bench.wait(STEP_S);
    let left = bench.view().left;
    assert_eq!((left.messages, left.back), (None, None));
    let refused = Err(Refused::KeyInhibited);
    assert_eq!(bench.touch(Touch::Back), refused);
    assert_eq!(bench.touch(Touch::Messages), refused);
    assert_eq!(bench.press(Key::Home), refused);
    assert_eq!(bench.press(Key::DirectTo), refused);
    bench.down(Key::Home);
    bench.wait(1.0);
    assert_eq!(bench.view().notice, None);
    self_test(&bench);
}

// NPW-018
#[test]
fn the_self_test_lists_its_values_under_their_names() {
    let mut bench = Bench::testing();
    bench.inputs.selected_course = Direction::new(275.0).ok();
    bench.wait(STEP_S);
    let lines = self_test(&bench).lines.map(|line| match line {
        SelfTestLine::Word(name, word) => format!("{name} {word}"),
        SelfTestLine::Degrees(name, degrees) => {
            format!("{name} {:?}", degrees.map(Direction::get))
        }
    });
    let expected = [
        "LCDI Half Left",
        "LFLG Out of View",
        "VCDI Half Up",
        "VFLG Out of View",
        "TO/FROM To",
        "ANNUN On",
        "OBS Some(275.0)",
        "DTK Some(150.0)",
    ];
    assert_eq!(lines, expected);
}

// NPW-019
#[test]
fn without_a_course_selector_the_self_test_has_no_course_and_not_zero() {
    let mut bench = Bench::testing();
    let course = |bench: &Bench| self_test(bench).lines[6];
    assert_eq!(course(&bench), SelfTestLine::Degrees("OBS", None));
    let north = Direction::new(0.0).ok();
    bench.inputs.selected_course = north;
    bench.wait(STEP_S);
    assert_eq!(course(&bench), SelfTestLine::Degrees("OBS", north));
}

// NPW-017, NPW-020
#[test]
fn the_outputs_carry_the_test_values_while_the_page_is_open_and_no_longer() {
    let mut bench = Bench::starting(Memory::new(), None);
    bench.touch(Touch::Anywhere).unwrap();
    assert_eq!(bench.unit.course_output(), None);
    bench.touch(Touch::Continue).unwrap();
    let test = CourseOutput {
        lateral: Some(-0.5),
        vertical: Some(0.5),
        to_from: Some(ToFrom::To),
        annunciators: true,
        desired_track: Direction::new(150.0).ok(),
    };
    assert_eq!(bench.unit.course_output(), Some(test));
    bench.touch(Touch::Continue).unwrap();
    assert_eq!(bench.unit.course_output(), None);
}

// NPW-016
#[test]
fn the_databases_can_be_used_only_after_the_start_pages() {
    let mut bench = Bench::testing();
    assert_eq!(bench.unit.databases(), None);
    bench.touch(Touch::Continue).unwrap();
    assert!(bench.unit.databases().is_some());
}

// NPW-027, NPW-028
#[test]
fn keys_that_are_held_at_the_start_lead_to_no_other_mode() {
    for key in [Key::DirectTo, Key::Home] {
        let mut bench = Bench::new();
        bench.down(key);
        bench.lose_supply();
        assert!(matches!(bench.unit.screen(), Some(Screen::Start(_))));
        bench.wait(3.0);
        assert!(matches!(bench.unit.screen(), Some(Screen::Start(_))));
    }
}
