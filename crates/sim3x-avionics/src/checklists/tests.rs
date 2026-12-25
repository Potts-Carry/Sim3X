//! Reading checklists from a text.

use alloc::string::ToString;
use alloc::vec;

use super::*;

fn check(challenge: &str, response: &str) -> CheckItem {
    CheckItem::Check {
        challenge: challenge.to_owned(),
        response: response.to_owned(),
    }
}

fn list(group: &str, title: &str, items: Vec<CheckItem>) -> Checklist {
    Checklist {
        group: group.to_owned(),
        title: title.to_owned(),
        items,
    }
}

#[test]
fn groups_lists_items_notes_and_warnings_are_read() {
    let text = "\u{feff}// ours\r\n\
        # Normal\r\n\
        ## Before Start\r\n\
        - Brakes: TEST, SET\r\n\
        \r\n\
        > Passengers know the exits.\r\n\
        -  Departure at 12: 30 :  NOTED \r\n\
        ##Takeoff\r\n\
        -Flaps: UP\r\n\
        # Emergency\r\n\
        ## Engine Fire\r\n\
        ! Do not restart the engine.\r\n\
        - Mixture: CUT OFF";
    let read = read(text).unwrap();
    let before = vec![
        check("Brakes", "TEST, SET"),
        CheckItem::Note("Passengers know the exits.".to_owned()),
        check("Departure at 12: 30", "NOTED"),
    ];
    let fire = vec![
        CheckItem::Warning("Do not restart the engine.".to_owned()),
        check("Mixture", "CUT OFF"),
    ];
    assert_eq!(
        read,
        [
            list("Normal", "Before Start", before),
            list("Normal", "Takeoff", vec![check("Flaps", "UP")]),
            list("Emergency", "Engine Fire", fire),
        ]
    );
}

#[test]
fn a_mistake_is_told_with_its_line() {
    use ChecklistFlaw as Flaw;
    let long = "x".repeat(57);
    for (text, line, flaw) in [
        ("", 1, Flaw::NoLists),
        ("// nothing\n\n", 2, Flaw::NoLists),
        ("# Normal", 1, Flaw::Empty),
        ("# Normal\n# Emergency\n## Fire\n- A: B", 1, Flaw::Empty),
        ("# Normal\n## Start", 2, Flaw::Empty),
        ("# Normal\n\n## Start\n## Taxi\n- A: B", 3, Flaw::Empty),
        ("# Normal\n## Start\n- A: B\n# Emergency", 4, Flaw::Empty),
        ("## Start\n- A: B", 1, Flaw::NoGroup),
        ("- A: B", 1, Flaw::NoList),
        (
            "# Normal\n## Start\n- A: B\n# Emergency\n- C: D",
            5,
            Flaw::NoList,
        ),
        ("# Normal\n## Start\n- Brakes", 3, Flaw::NoResponse),
        ("# Normal\n## Start\n- Brakes:", 3, Flaw::NoResponse),
        ("# Normal\n## Start\nBrakes: SET", 3, Flaw::UnknownMark),
        ("# Normal\n### Start", 2, Flaw::UnknownMark),
        ("#\n## Start", 1, Flaw::NoWords),
        ("# Normal\n## Start\n!", 3, Flaw::NoWords),
        ("# Normal\n## Start\n- A: \u{fffd}", 3, Flaw::NotText),
        (&format!("# N\n## S\n- {long}: B"), 3, Flaw::LongWords),
    ] {
        let fault = read(text).unwrap_err();
        assert_eq!(fault, ChecklistFault { line, flaw }, "{text:?}");
        assert!(fault.message().contains(&line.to_string()));
    }
}

#[test]
fn there_is_an_end_to_what_a_text_may_hold() {
    let lists = |count| "## S\n- A: B\n".repeat(count);
    let read_lists = |count| read(&format!("# N\n{}", lists(count)));
    assert_eq!(read_lists(100).unwrap().len(), 100);
    let flaw = ChecklistFlaw::TooMany;
    assert_eq!(read_lists(101), Err(ChecklistFault { line: 202, flaw }));
    let read_items = |count| read(&format!("# N\n## S\n{}", "- A: B\n".repeat(count)));
    assert!(read_items(100).is_ok());
    assert_eq!(read_items(101), Err(ChecklistFault { line: 103, flaw }));
    let comment = "/".repeat(LONGEST);
    let endless = format!("{comment}\n# N\n## S\n- A: B");
    assert_eq!(read(&endless).unwrap_err().flaw, flaw);
}

#[test]
fn the_text_the_readme_shows_can_be_read() {
    let readme = include_str!("../../README.md");
    let example = readme.split("```text\n").nth(1).unwrap();
    let example = example.split("```").next().unwrap();
    let lists = read(example).unwrap();
    let titles: Vec<&str> = lists.iter().map(|list| list.title.as_str()).collect();
    assert_eq!(titles, ["Before Start", "Engine Fire During Start"]);
}
