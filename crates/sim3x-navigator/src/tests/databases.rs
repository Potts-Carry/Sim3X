use super::*;

fn database(kind: DatabaseKind, cycle: &str, days: Option<[u32; 2]>) -> Database {
    Database {
        kind,
        name: Text::new("Name").unwrap(),
        cycle: Text::new(cycle).unwrap(),
        from: days.map(|[from, _]| Day::new(from)),
        until: days.map(|[_, until]| Day::new(until)),
    }
}

fn list(databases: &[Database]) -> Databases {
    core::array::from_fn(|place| databases.get(place).copied())
}

fn with(databases: &[Database]) -> Memory {
    Memory {
        databases: list(databases),
        ..Memory::new()
    }
}

fn card(databases: &[Database]) -> Option<Card> {
    Some(Card::Readable(list(databases)))
}

const OLD: [u32; 2] = [20_750, 20_777];
const NOW: [u32; 2] = [20_800, 20_827];
const NEXT: [u32; 2] = [20_828, 20_855];

fn cycles(databases: Databases) -> Vec<String> {
    let cycles = databases.into_iter().flatten();
    cycles.map(|d| d.cycle.as_str().to_owned()).collect()
}

/// The page after the start picture.
fn after_the_picture(memory: Memory, card: Option<Card>) -> Bench {
    let mut bench = Bench::starting(memory, card);
    bench.touch(Touch::Anywhere).unwrap();
    bench
}

fn offered(bench: &Bench) -> Vec<(String, bool)> {
    let PageView::Updates(page) = bench.page() else {
        return Vec::new();
    };
    let lines = page.lines.into_iter().flatten();
    let line = |line: UpdateLine| (line.database.cycle.as_str().to_owned(), line.is_chosen);
    lines.map(line).collect()
}

// NPW-009, NPW-010
#[test]
fn each_database_has_its_cycle_and_its_last_day_and_an_old_one_is_amber() {
    let last = [TODAY, TODAY].map(|_| [20_785, 20_812]);
    let memory = with(&[
        database(DatabaseKind::Navigation, "2612", Some(last[0])),
        database(DatabaseKind::Obstacles, "26B8", Some([20_756, 20_811])),
        database(DatabaseKind::Basemap, "16M1", None),
    ]);
    let bench = after_the_picture(memory, None);
    let PageView::Databases(page) = bench.page() else {
        panic!("{:?}", bench.page());
    };
    let lines = page.lines.into_iter().flatten().map(|line| {
        let until = line.until.map(|day| day.to_string());
        (line.cycle.as_str().to_owned(), until, line.ink)
    });
    let until = |day: &str| Some(day.to_owned());
    let expected = [
        ("2612".to_owned(), until("25-DEC-26"), Ink::White),
        ("26B8".to_owned(), until("24-DEC-26"), Ink::Amber),
        ("16M1".to_owned(), None, Ink::White),
    ];
    assert!(lines.eq(expected));
}

#[test]
fn on_a_day_nobody_knows_no_database_is_said_to_be_old() {
    let old = database(DatabaseKind::Navigation, "2610", Some(OLD));
    let mut bench = after_the_picture(with(&[old]), None);
    bench.inputs.satellites.clock = None;
    bench.wait(STEP_S);
    let PageView::Databases(page) = bench.page() else {
        panic!("{:?}", bench.page());
    };
    assert_eq!(page.lines[0].unwrap().ink, Ink::White);
}

// NPW-012, NPW-013
#[test]
fn a_card_offers_what_is_effective_today_and_not_in_the_unit_yet() {
    let kept = database(DatabaseKind::Navigation, "2612", Some(NOW));
    let on_card = card(&[
        kept,
        database(DatabaseKind::Navigation, "2613", Some(NEXT)),
        database(DatabaseKind::Obstacles, "26B7", Some(OLD)),
        database(DatabaseKind::AirportMaps, "26S8", Some(NOW)),
        database(DatabaseKind::Charts, "C12", Some(NOW)),
    ]);
    let mut bench = after_the_picture(with(&[kept]), on_card);
    assert_eq!(offered(&bench), [("26S8".to_owned(), true)]);
    assert_eq!(bench.view().right, Right::Update(true));
    bench.touch(Touch::Update).unwrap();
    assert!(matches!(bench.page(), PageView::Databases(_)));
    assert_eq!(cycles(bench.unit.memory().databases), ["2612", "26S8"]);
}

// NPW-012
#[test]
fn an_update_takes_the_place_of_the_old_one_and_can_be_declined() {
    let kept = database(DatabaseKind::Navigation, "2611", Some(OLD));
    let new = database(DatabaseKind::Navigation, "2612", Some(NOW));
    let mut declined = after_the_picture(with(&[kept]), card(&[new]));
    let mut taken = declined;
    declined.touch(Touch::Back).unwrap();
    assert!(matches!(declined.page(), PageView::Databases(_)));
    assert_eq!(cycles(declined.unit.memory().databases), ["2611"]);
    taken.touch(Touch::Update).unwrap();
    assert_eq!(cycles(taken.unit.memory().databases), ["2612"]);
}

#[test]
fn only_what_is_chosen_is_taken_and_nothing_chosen_is_refused() {
    let new = [
        database(DatabaseKind::Navigation, "2612", Some(NOW)),
        database(DatabaseKind::Obstacles, "26B8", Some(NOW)),
    ];
    let mut bench = after_the_picture(Memory::new(), card(&new));
    let refused = Err(Refused::KeyInhibited);
    assert_eq!(bench.touch(Touch::Choose(2)), refused);
    assert_eq!(bench.touch(Touch::Choose(usize::MAX)), refused);
    bench.touch(Touch::Choose(0)).unwrap();
    bench.touch(Touch::Choose(1)).unwrap();
    assert_eq!(bench.view().right, Right::Update(false));
    assert_eq!(bench.touch(Touch::Update), refused);
    bench.touch(Touch::Choose(1)).unwrap();
    bench.touch(Touch::Update).unwrap();
    assert_eq!(cycles(bench.unit.memory().databases), ["26B8"]);
}

// NPW-013
#[test]
fn without_anything_new_the_crew_is_not_asked() {
    let kept = database(DatabaseKind::Navigation, "2612", Some(NOW));
    let later = database(DatabaseKind::Navigation, "2613", Some(NEXT));
    for on_card in [
        None,
        Some(Card::Unreadable),
        card(&[]),
        card(&[kept, later]),
    ] {
        let bench = after_the_picture(with(&[kept]), on_card);
        assert!(
            matches!(bench.page(), PageView::Databases(_)),
            "{on_card:?}"
        );
    }
}

// NPW-014
#[test]
fn with_the_small_knob_held_when_power_comes_everything_on_the_card_is_offered() {
    let kept = database(DatabaseKind::Navigation, "2612", Some(NOW));
    let later = database(DatabaseKind::Navigation, "2613", Some(NEXT));
    let mut bench = Bench::of(with(&[kept]), setup());
    bench.inputs.card = card(&[kept, later]);
    bench.down(Key::SmallKnob);
    bench.lose_supply();
    bench.up(Key::SmallKnob).unwrap();
    bench.touch(Touch::Anywhere).unwrap();
    let both = [("2612".to_owned(), true), ("2613".to_owned(), true)];
    assert_eq!(offered(&bench), both);
}

// NDB-001, NDB-002
#[test]
fn without_the_card_terrain_and_charts_are_gone_and_navigation_data_are_not() {
    let kept = database(DatabaseKind::Navigation, "2612", Some(NOW));
    let mut bench = Bench::of(with(&[kept]), setup());
    bench.inputs.card = card(&[
        database(DatabaseKind::Terrain, "13T1", None),
        database(DatabaseKind::Charts, "C12", Some(NOW)),
    ]);
    bench.wait(STEP_S);
    let usable = |bench: &Bench| cycles(bench.unit.databases().unwrap());
    assert_eq!(usable(&bench), ["2612", "13T1", "C12"]);
    for gone in [None, Some(Card::Unreadable)] {
        bench.inputs.card = gone;
        bench.wait(STEP_S);
        assert_eq!(usable(&bench), ["2612"]);
    }
}

// NDB-001
#[test]
fn each_kind_of_database_has_its_place() {
    use DatabaseKind::{AirportMaps, Basemap, Charts, Navigation, Obstacles, Terrain};
    for kind in [Navigation, Basemap, AirportMaps, Obstacles] {
        assert!(!kind.is_on_card(), "{kind:?}");
    }
    assert!(Terrain.is_on_card() && Charts.is_on_card());
}

// NDB-003
#[test]
fn navigation_data_last_28_days_and_obstacles_and_airport_maps_56() {
    let days = [
        DatabaseKind::Navigation,
        DatabaseKind::Obstacles,
        DatabaseKind::AirportMaps,
        DatabaseKind::Basemap,
    ]
    .map(DatabaseKind::cycle_days);
    assert_eq!(days, [Some(28), Some(56), Some(56), None]);
}

// NDB-004
#[test]
fn a_navigation_database_that_is_out_of_date_goes_on_being_used() {
    let old = database(DatabaseKind::Navigation, "2610", Some(OLD));
    let bench = Bench::of(with(&[old]), setup());
    assert!(old.is_out_of_date(Some(TODAY)));
    assert_eq!(cycles(bench.unit.databases().unwrap()), ["2610"]);
}

// NDB-005
#[test]
fn obstacles_are_not_used_from_180_days_after_their_last_day_on() {
    let usable = |kind, until| {
        let old = database(kind, "2601", Some([20_500, until]));
        let bench = Bench::of(with(&[old]), setup());
        cycles(bench.unit.databases().unwrap()).len()
    };
    let last = 20_812 - 180;
    assert_eq!(usable(DatabaseKind::Obstacles, last + 1), 1);
    assert_eq!(usable(DatabaseKind::Obstacles, last), 0);
    assert_eq!(usable(DatabaseKind::AirportMaps, last), 1);
}
