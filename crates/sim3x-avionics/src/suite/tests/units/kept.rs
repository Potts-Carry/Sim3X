//! The memory that is written while units are not heard.

use super::*;
use crate::suite::radios::TransponderMode;

const LOST: [&str; 3] = ["transponder-link", "radio1-link", "navigator"];

/// The power goes and comes back: the memory is a file in between.
fn powered_on(flier: &Flier) -> Suite {
    let kept = postcard::to_allocvec(&flier.suite.memory()).unwrap();
    Suite::remembering(c172s("N12345"), postcard::from_bytes(&kept).unwrap())
}

/// Every unit as it was set last, with nothing heard of any.
fn unheard() -> Flier {
    let mut flier = Flier::touring();
    for command in [
        RadioCommand::Code(0o4321),
        RadioCommand::VisualCode,
        RadioCommand::Code(0o2345),
        RadioCommand::Ident,
        RadioCommand::Active(TunerId::Com(0), 124_700),
        RadioCommand::Standby(TunerId::Nav(0), VOR_KHZ),
    ] {
        assert_eq!(ask(&mut flier, command), Ok(()));
    }
    for failure in LOST {
        switch(&mut flier, failure, true);
    }
    flier.fly(1.0);
    flier
}

#[test]
fn it_holds_what_was_set_last() {
    let flier = unheard();
    let kept = flier.suite.memory();
    assert_eq!(kept.radios.as_ref(), Some(&flier.suite.radios));
    let planned = kept.plans.unwrap().navigator.unwrap();
    let flown = &flier.suite.fms.navigator.flown;
    assert_eq!((&planned.plan, &planned.leg), (&flown.plan, &flown.leg));
    assert_eq!(names(flown), ["VPBRG", "KTST"]);
}

#[test]
fn the_units_come_up_with_it_and_are_not_heard_until_their_lines_are_whole() {
    let mut flier = unheard();
    let before = flier.suite.clone();
    flier.suite = powered_on(&flier);
    for _ in 0..2 {
        let suite = &flier.suite;
        assert_eq!(suite.radios.com, before.radios.com);
        assert_eq!(suite.radios.nav, before.radios.nav);
        let transponder = &suite.radios.transponder;
        let codes = (transponder.code, transponder.before_vfr);
        assert_eq!((codes, transponder.ident_s), ((0o2345, 0o4321), 0.0));
        assert_eq!(names(&suite.fms.navigator.flown), ["VPBRG", "KTST"]);
        flier.fly(1.0);
    }
    assert_eq!(flier.suite.fms.steering, Steering::Reverted);
    for command in [
        RadioCommand::Code(0o1234),
        RadioCommand::Swap(TunerId::Com(0)),
    ] {
        assert_eq!(ask(&mut flier, command), Err(Refusal::UnitSilent));
    }
    for failure in LOST {
        switch(&mut flier, failure, false);
    }
    flier.fly(6.0);
    let suite = &flier.suite;
    assert_eq!(suite.fms.steering, Steering::External);
    assert_eq!(suite.radios.com, before.radios.com);
    assert_eq!(suite.fms.plan, before.fms.navigator.flown.plan);
}

/// Today's, and to be changed: it is to come up in the mode it had.
#[test]
fn the_transponder_comes_up_with_altitude_whatever_its_mode_was() {
    for mode in [TransponderMode::Standby, TransponderMode::On] {
        let mut flier = Flier::touring();
        assert_eq!(ask(&mut flier, RadioCommand::Transponder(mode)), Ok(()));
        switch(&mut flier, "transponder-link", true);
        let kept = flier.suite.memory().radios.unwrap();
        assert_eq!(kept.transponder.mode, mode);
        let suite = powered_on(&flier);
        assert_eq!(suite.radios.transponder.mode, TransponderMode::Altitude);
    }
}

/// The navigator is chosen still after it has failed, unless the crew has gone on with
/// another plan.
#[test]
fn the_navigator_steers_again_unless_the_crew_went_on_without_it() {
    for (changed, source, steering) in [
        (false, PlanSource::Navigator, Steering::External),
        (true, PlanSource::Internal, Steering::Internal),
    ] {
        let mut flier = Flier::touring();
        switch(&mut flier, "navigator-link", true);
        if changed {
            flier.send(plan(insert("DELTA", 12.0)));
        }
        let kept = flier.suite.memory().plans.unwrap();
        assert_eq!(kept.source, Some(source));
        assert_eq!(kept.own.unwrap().plan, flier.suite.fms.own.plan);
        assert_eq!(kept.navigator.unwrap().plan.legs.len(), 2);
        assert_eq!(powered_on(&flier).fms.steering, steering);
    }
}
