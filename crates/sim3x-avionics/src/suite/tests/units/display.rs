//! The display starts again alone, and the units go on meanwhile.

use super::*;
use crate::demo::LOCALIZER_KHZ;
use crate::suite::fms::Health;
use crate::suite::radios::TransponderMode;

fn is_on(flier: &Flier) -> bool {
    flier.suite.status.display.is_on()
}

fn restart(flier: &mut Flier) {
    flier.send(Command::RestartDisplay);
    assert!(!is_on(flier));
}

fn wait(flier: &mut Flier) {
    assert!(flier.fly_until(60.0, is_on), "it never starts");
}

/// A few seconds before the first of two more waypoints.
fn before_a_waypoint() -> Flier {
    let mut flier = Flier::at(270.0, 34.0, 90.0);
    for (ident, nm) in [("ALPHA", 35.0), ("BRAVO", 30.0), ("CHARL", 20.0)] {
        flier.send(plan(insert(ident, nm)));
    }
    let near = |flier: &Flier| {
        let guidance = flier.suite.fms.guidance;
        let left_nm = guidance.and_then(|guidance| guidance.distance_nm);
        left_nm.is_some_and(|nm| nm < 0.2)
    };
    assert!(flier.fly_until(200.0, near));
    assert_eq!(flier.suite.fms.active_index(), Some(1));
    flier
}

#[test]
fn the_units_go_on_and_are_worked_while_it_is_dark() {
    let mut flier = before_a_waypoint();
    let [com, nav] = [TunerId::Com(0), TunerId::Nav(0)];
    let mode = RadioCommand::Transponder(TransponderMode::On);
    for command in [mode, RadioCommand::Ident] {
        assert_eq!(ask(&mut flier, command), Ok(()));
    }
    restart(&mut flier);
    for command in [
        Command::Radio(RadioCommand::Code(0o4321)),
        Command::Radio(RadioCommand::Active(com, 124_700)),
        Command::Radio(RadioCommand::Active(nav, LOCALIZER_KHZ)),
        at_navigator(insert("DELTA", 10.0)),
    ] {
        assert_eq!(flier.ask(command.clone()), Ok(()), "{command:?}");
    }
    flier.fly(10.0);
    assert!(!is_on(&flier));
    let ident_s = flier.suite.radios.transponder.ident_s;
    assert!((ident_s - 8.0).abs() < 1e-6, "{ident_s}");
    // The navigator has gone on to its next leg.
    let theirs = &flier.suite.fms.navigator.flown;
    assert_eq!(theirs.active_index(), Some(2));
    wait(&mut flier);
    let Suite { radios, fms, .. } = &flier.suite;
    let transponder = &radios.transponder;
    let set = (transponder.code, transponder.mode);
    assert_eq!(set, (0o4321, TransponderMode::On));
    assert_eq!(radios.com[0].active_khz, 124_700);
    assert_eq!(radios.nav[0].active_khz, LOCALIZER_KHZ);
    assert_eq!(
        (fms.steering, fms.active_index()),
        (Steering::External, Some(2))
    );
    assert_eq!(names(fms), ["ALPHA", "BRAVO", "CHARL", "DELTA"]);
}

#[test]
fn a_navigator_lost_before_it_is_lost_after_it() {
    for failure in ["navigator", "navigator-link"] {
        let mut flier = Flier::touring();
        switch(&mut flier, failure, true);
        restart(&mut flier);
        wait(&mut flier);
        let fms = &flier.suite.fms;
        assert_eq!(fms.steering, Steering::Reverted, "{failure}");
        assert_eq!(fms.navigator.health, Health::Lost, "{failure}");
        assert_eq!(names(&fms.own), names(&fms.navigator.flown), "{failure}");
        switch(&mut flier, failure, false);
        flier.fly(4.5);
        assert_eq!(flier.suite.fms.steering, Steering::Reverted, "{failure}");
        flier.fly(1.0);
        assert_eq!(flier.suite.fms.steering, Steering::External, "{failure}");
    }
}

/// Today's: the display no longer knows that the navigator has not heard of a change. The
/// next one hands over both.
#[test]
fn a_change_the_navigator_did_not_hear_stays_with_the_display() {
    let mut flier = Flier::touring();
    switch(&mut flier, "navigator-link", true);
    flier.send(plan(insert("DELTA", 12.0)));
    restart(&mut flier);
    wait(&mut flier);
    switch(&mut flier, "navigator-link", false);
    flier.fly(10.0);
    let planned = |flier: &Flier| {
        let fms = &flier.suite.fms;
        [&fms.own, &fms.navigator.flown].map(|flown| flown.plan.legs.len())
    };
    assert_eq!(flier.suite.fms.steering, Steering::Internal);
    assert_eq!(planned(&flier), [3, 2]);
    flier.send(plan(insert("ECHO", 10.0)));
    assert_eq!(planned(&flier), [4, 4]);
}

/// What waits for an answer at the display is gone, what waits at the navigator is not.
#[test]
fn a_plan_that_waits_is_kept_by_the_navigator_only() {
    for (source, before, after) in [
        (PlanSource::Navigator, [false, true], [false, true]),
        (PlanSource::Internal, [true, false], [false, false]),
    ] {
        let mut flier = Flier::touring();
        flier.send(plan(PlanCommand::Source(source)));
        let offered = plan(offer(&flier));
        flier.send(offered);
        assert_eq!(waits(&flier), before);
        restart(&mut flier);
        wait(&mut flier);
        assert_eq!(waits(&flier), after);
    }
}
