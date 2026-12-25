use alloc::vec;
use alloc::vec::Vec;

use super::*;
use crate::command::{Command, Select, Setting};
use crate::demo::Flier;
use crate::sensed::{Sensed, Standby};

const STEP_S: f64 = 0.5;

/// One step: what the two altimeters are on, and what is to come of it.
struct Row {
    what: &'static str,
    ours: f64,
    standby: Option<f64>,
    enabled: bool,
    taken: Option<f64>,
    asked: Option<f64>,
    follows: bool,
}

fn row(what: &'static str, ours: f64, standby: f64) -> Row {
    Row {
        what,
        ours,
        standby: Some(standby),
        enabled: true,
        taken: None,
        asked: None,
        follows: false,
    }
}

fn walk(rows: Vec<Row>) {
    let mut sync = BaroSync::default();
    for row in rows {
        let taken = sync.step(row.enabled, row.ours, row.standby, STEP_S);
        assert_eq!(taken, row.taken, "{}", row.what);
        assert_eq!(sync.asked(), row.asked, "{}", row.what);
        assert_eq!(sync.follows(), row.follows, "{}", row.what);
    }
}

#[test]
fn a_setting_turned_here_is_asked_of_the_standby_until_it_has_it() {
    let asking = |row: Row| Row {
        asked: Some(row.ours),
        ..row
    };
    walk(vec![
        row("they differ from the start", 29.92, 30.00),
        asking(row("turned here", 29.93, 30.00)),
        asking(row("turned on before it has answered", 29.94, 30.00)),
        asking(row("it answers the first turn", 29.94, 29.93)),
        row("it has it", 29.94, 29.94),
        asking(row("turned again", 29.95, 29.94)),
        asking(row("it does not answer", 29.95, 29.94)),
        asking(row("nor now", 29.95, 29.94)),
        row("it does not follow: it is left alone", 29.95, 29.94),
        row("and stays so", 29.95, 29.94),
    ]);
}

#[test]
fn a_setting_turned_on_the_standby_is_taken_over_and_marked_while_it_changes() {
    let marked = |row: Row| Row {
        follows: true,
        ..row
    };
    let taking = |inhg: f64, row: Row| Row {
        taken: Some(inhg),
        follows: true,
        ..row
    };
    walk(vec![
        row("both alike", 29.92, 29.92),
        taking(29.95, row("turned there", 29.92, 29.95)),
        marked(row("taken over", 29.95, 29.95)),
        taking(29.99, row("turned on", 29.95, 29.99)),
        marked(row("half a second", 29.99, 29.99)),
        marked(row("a second", 29.99, 29.99)),
        marked(row("a second and a half", 29.99, 29.99)),
        row("two seconds", 29.99, 29.99),
        taking(30.01, row("turned once more", 29.99, 30.01)),
        Row {
            asked: Some(30.05),
            ..row(
                "turned here meanwhile: this one is not marked",
                30.05,
                30.01,
            )
        },
    ]);
}

#[test]
fn nothing_is_exchanged_while_it_is_disabled_or_the_standby_tells_nothing() {
    let disabled = |row: Row| Row {
        enabled: false,
        ..row
    };
    let silent = |row: Row| Row {
        standby: None,
        ..row
    };
    walk(vec![
        row("both alike", 29.92, 29.92),
        disabled(row("switched off", 29.92, 29.92)),
        disabled(row("turned here", 30.10, 29.92)),
        disabled(row("turned there", 30.10, 29.80)),
        row("switched on: neither is changed by that", 30.10, 29.80),
        silent(row("the standby is silent", 30.10, 0.0)),
        silent(row("turned here", 30.20, 0.0)),
        row("it is back", 30.20, 29.80),
    ]);
}

fn standby(sensed: &mut Sensed, inhg: f64) {
    sensed.standby = Some(Standby {
        air: sensed.air,
        attitude: sensed.attitude,
        baro_inhg: Some(inhg),
    });
}

#[test]
fn the_altimeters_of_the_aircraft_go_together() {
    let mut flier = Flier::touring();
    flier.fault = |sensed| standby(sensed, 29.92);
    flier.send(Command::Select(Select::Baro(29.92)));
    flier.fly(3.0);
    // Turned on the standby.
    flier.fault = |sensed| standby(sensed, 30.02);
    flier.fly(0.2);
    assert!((flier.suite.selections.baro_inhg - 30.02).abs() < 1e-9);
    assert!(flier.suite.baro_sync.follows());
    flier.fly(3.0);
    assert!(!flier.suite.baro_sync.follows());
    // Turned here.
    flier.send(Command::Select(Select::Baro(29.80)));
    flier.fly(0.1);
    assert_eq!(flier.suite.baro_sync.asked(), Some(29.80));
    // Disabled in the setup, each keeps its own.
    let mut pfd = flier.suite.settings.pfd;
    pfd.baro_sync = false;
    flier.send(Command::Set(Setting::Pfd(pfd)));
    flier.fault = |sensed| standby(sensed, 30.10);
    flier.fly(0.2);
    assert!((flier.suite.selections.baro_inhg - 29.80).abs() < 1e-9);
    assert_eq!(flier.suite.baro_sync.asked(), None);
}
