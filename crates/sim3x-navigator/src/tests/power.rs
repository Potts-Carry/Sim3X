use super::*;

fn picture(bench: &Bench) -> Option<StartPicture> {
    match bench.unit.screen() {
        Some(Screen::Start(picture)) => Some(picture),
        _ => None,
    }
}

// NPW-001, NPW-004
#[test]
fn when_its_supply_comes_the_start_picture_stands_with_the_names_of_the_setup() {
    let bench = Bench::starting(Memory::new(), None);
    let picture = picture(&bench).unwrap();
    assert_eq!(picture.product, PRODUCT);
    assert!(picture.is_testing);
    assert!(bench.unit.is_on());
    assert!(!bench.unit.is_started());
}

// NPW-002
#[test]
fn the_test_annunciations_have_gone_within_thirty_seconds() {
    let mut bench = Bench::starting(Memory::new(), None);
    bench.wait(9.5);
    assert!(picture(&bench).unwrap().is_testing);
    bench.wait(20.25);
    assert!(!picture(&bench).unwrap().is_testing);
}

// NPW-003
#[test]
fn the_keys_are_lit_for_a_moment_when_power_comes() {
    let mut bench = Bench::starting(Memory::new(), None);
    assert!(bench.unit.has_keys_lit_for_test());
    bench.wait(1.0);
    assert!(!bench.unit.has_keys_lit_for_test());
    assert!(!Bench::new().unit.has_keys_lit_for_test());
}

// NPW-006
#[test]
fn the_start_picture_does_not_go_by_itself() {
    let mut bench = Bench::starting(Memory::new(), None);
    bench.wait(600.0);
    assert!(picture(&bench).is_some());
}

#[test]
fn a_unit_that_is_fed_from_the_first_step_has_been_working_all_along() {
    let bench = Bench::new();
    assert!(bench.unit.is_started());
    assert!(bench.is_home());
    assert!(!bench.view().bar.is_testing);
}

#[test]
fn without_supply_it_is_dark_tells_nothing_and_does_nothing() {
    let mut bench = Bench::new();
    bench.inputs.faults.fan = true;
    bench.wait(1.0);
    bench.inputs.is_fed = false;
    bench.wait(STEP_S);
    assert_eq!(bench.unit.screen(), None);
    assert_eq!(bench.unit.position(), None);
    assert_eq!(bench.unit.course_output(), None);
    assert_eq!(bench.unit.navigation(), None);
    assert_eq!(bench.unit.databases(), None);
    assert!(!bench.unit.has_unread_message());
    let refused = Err(Refused::UnitSilent);
    assert_eq!(bench.touch(Touch::Messages), refused);
    assert_eq!(bench.unit.act(Action::Down(Key::Home)), refused);
    assert_eq!(bench.up(Key::Home), refused);
}

#[test]
fn before_anybody_told_of_its_supply_it_says_nothing() {
    let mut unit = Navigator::remembered(Memory::new(), setup());
    assert_eq!(unit.screen(), None);
    let touch = Action::Touch(Touch::Messages);
    assert_eq!(unit.act(touch), Err(Refused::UnitSilent));
}

#[test]
fn a_failed_picture_is_dark_and_the_unit_goes_on() {
    let mut bench = Bench::new();
    bench.inputs.faults.picture = true;
    bench.wait(STEP_S);
    assert_eq!(bench.unit.screen(), None);
    assert!(bench.unit.position().is_some());
    bench.inputs.faults.picture = false;
    bench.wait(STEP_S);
    assert!(bench.is_home());
}

#[test]
fn pages_and_entries_are_gone_with_the_supply() {
    let mut bench = Bench::testing();
    bench.touch(Touch::FuelFlow).unwrap();
    bench.touch(Touch::Digit(9)).unwrap();
    bench.lose_supply();
    assert!(picture(&bench).is_some());
    bench.touch(Touch::Anywhere).unwrap();
    assert_eq!(bench.touch(Touch::Back), Err(Refused::KeyInhibited));
    assert_eq!(bench.unit.memory().fuel, Fuel::default());
}

// NPW-038, NMS-034
#[test]
fn settings_that_cannot_be_read_give_the_defaults_and_a_message_until_the_next_start() {
    let mut bench = Bench::new();
    bench.unit = Navigator::without_memory(Memory::new(), setup());
    bench.wait(STEP_S);
    assert_eq!(bench.messages(), [Message::DataLost]);
    bench.touch(Touch::Messages).unwrap();
    bench.touch(Touch::Messages).unwrap();
    assert_eq!(bench.messages(), [Message::DataLost]);
    bench.lose_supply();
    assert!(!bench.unit.has_unread_message());
}

// NPW-038
#[test]
fn a_unit_that_is_told_of_lost_settings_before_its_supply_comes_says_so_after_it() {
    let mut bench = Bench::new();
    bench.unit = Navigator::without_memory(Memory::new(), setup());
    bench.lose_supply();
    assert!(bench.unit.has_unread_message());
}
