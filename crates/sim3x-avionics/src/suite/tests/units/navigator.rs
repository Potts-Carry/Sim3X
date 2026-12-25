//! The external navigator.

use super::*;
use crate::suite::fms::{Answer, Health, NavigatorMessage, WidestScale};

/// The plan of the display is flown, and shared.
fn alone() -> Flier {
    let mut flier = Flier::touring();
    flier.send(plan(PlanCommand::Source(PlanSource::Internal)));
    flier.fly(STEP_S);
    flier
}

fn theirs(flier: &Flier) -> Vec<String> {
    names(&flier.suite.fms.navigator.flown)
}

/// Its position goes to the transponder, for the broadcast and for the traffic.
///
/// Today's, and to be changed: where the first radio is part of the navigator, it goes with
/// the navigator's power.
#[test]
fn what_goes_with_it_depends_on_what_of_it_is_lost() {
    for (failure, located) in [
        ("navigator", false),
        ("navigator-link", true),
        ("navigator-setting", true),
        ("navigator-position", false),
    ] {
        let mut flier = Flier::touring();
        let before = flier.suite.clone();
        let given = |flier: &Flier| {
            let Suite { sensed, radios, .. } = &flier.suite;
            let broadcast = radios.transponder.broadcast(sensed);
            [sensed.traffic.is_some(), broadcast.is_some()]
        };
        assert_eq!(given(&flier), [true; 2]);
        switch(&mut flier, failure, true);
        assert_eq!(given(&flier), [located; 2], "{failure}");
        let suite = &flier.suite;
        let reply = suite.radios.transponder.reply(&suite.sensed).unwrap();
        assert!(reply.altitude_ft.is_some(), "{failure}");
        assert!(suite.sensed.gps.is_some() && suite.sensed.weather.is_some());
        assert_eq!(suite.fms.steering, Steering::Reverted);
        assert!(suite.fms.guidance.is_some());
        assert_eq!(suite.fms.navigator.flown.plan, before.fms.plan);
        assert_eq!(suite.radios.com, before.radios.com);
        assert_eq!(suite.radios.nav, before.radios.nav);
        for id in [TunerId::Com(0), TunerId::Nav(0), TunerId::Com(1)] {
            assert_eq!(ask(&mut flier, RadioCommand::Swap(id)), Ok(()), "{id:?}");
        }
        // The traffic is back at once, though the navigator does not steer yet.
        switch(&mut flier, failure, false);
        assert_eq!(given(&flier), [true; 2], "{failure}");
        assert_eq!(flier.suite.fms.steering, Steering::Reverted);
    }
}

#[test]
fn who_can_work_it_depends_on_what_of_it_is_lost() {
    let off = Err(Refusal::Plan(PlanRefusal::NavigatorOff));
    let lost = Err(Refusal::Plan(PlanRefusal::NavigatorLost));
    for (failure, own_controls, sent) in [
        ("navigator", off, lost),
        ("navigator-link", Ok(()), lost),
        ("navigator-setting", Ok(()), Ok(())),
        ("navigator-position", Ok(()), Ok(())),
    ] {
        let mut flier = Flier::touring();
        switch(&mut flier, failure, true);
        let widest = flier.suite.fms.navigator.widest;
        for command in [
            Command::Navigator(NavigatorCommand::ReadMessages),
            Command::Navigator(NavigatorCommand::Scale(widest)),
            at_navigator(insert("DELTA", 12.0)),
        ] {
            let done = flier.ask(command.clone());
            assert_eq!(done, own_controls, "{failure} {command:?}");
        }
        let there = if own_controls.is_ok() { 3 } else { 2 };
        assert_eq!(theirs(&flier).len(), there, "{failure}");
        assert_eq!(flier.ask(plan(PlanCommand::Send)), sent, "{failure}");
        let source = plan(PlanCommand::Source(PlanSource::Navigator));
        assert_eq!(flier.ask(source), lost, "{failure}");
    }
}

/// The scale its crew has set and its plan are there when its power is back.
#[test]
fn it_keeps_its_plan_and_its_scale_without_power() {
    let mut flier = Flier::touring();
    let other = WidestScale::Terminal;
    assert_ne!(flier.suite.fms.navigator.widest, other);
    flier.send(Command::Navigator(NavigatorCommand::Scale(other)));
    let kept = flier.suite.fms.navigator.flown.plan.clone();
    switch(&mut flier, "navigator", true);
    flier.fly(20.0);
    switch(&mut flier, "navigator", false);
    let navigator = &flier.suite.fms.navigator;
    assert_eq!((&navigator.flown.plan, navigator.widest), (&kept, other));
    assert!(navigator.is_on() && navigator.flown.guidance.is_some());
}

/// It is followed again once it has been heard for five seconds without a break.
#[test]
fn a_loose_contact_does_not_give_the_lead_back() {
    for failure in ["navigator", "navigator-link", "navigator-setting"] {
        let mut flier = Flier::touring();
        for _ in 0..4 {
            switch(&mut flier, failure, true);
            assert_eq!(flier.suite.fms.navigator.health, Health::Lost);
            switch(&mut flier, failure, false);
            let since = Health::Returning(flier.uptime_s);
            flier.fly(4.9);
            let fms = &flier.suite.fms;
            assert_eq!(fms.navigator.health, since, "{failure}");
            assert_eq!(fms.steering, Steering::Reverted, "{failure}");
        }
        flier.fly(0.2);
        let fms = &flier.suite.fms;
        assert_eq!(fms.navigator.health, Health::Working, "{failure}");
        assert_eq!(fms.steering, Steering::External, "{failure}");
    }
}

#[test]
fn the_crew_may_follow_it_before_the_display_trusts_it() {
    let mut flier = Flier::touring();
    switch(&mut flier, "navigator-link", true);
    switch(&mut flier, "navigator-link", false);
    let source = plan(PlanCommand::Source(PlanSource::Navigator));
    assert_eq!(flier.ask(source), Ok(()));
    flier.fly(1.0);
    let fms = &flier.suite.fms;
    assert_eq!(fms.steering, Steering::External);
    assert!(matches!(fms.navigator.health, Health::Returning(_)));
    switch(&mut flier, "navigator-link", true);
    assert_eq!(flier.suite.fms.steering, Steering::Reverted);
}

/// A plan changed while the navigator does not hear it is handed over as it is by then: once
/// the navigator is trusted, or with the next change.
#[test]
fn changes_it_did_not_hear_are_handed_over_together() {
    for failure in ["navigator", "navigator-link"] {
        for changes_again in [false, true] {
            let mut flier = alone();
            flier.send(plan(insert("DELTA", 12.0)));
            assert_eq!(theirs(&flier).len(), 3, "at once");
            flier.fly(STEP_S);
            assert_eq!(theirs(&flier).len(), 3, "and after the next step");
            switch(&mut flier, failure, true);
            flier.send(plan(insert("ECHO", 10.0)));
            flier.send(plan(insert("FOXTR", 8.0)));
            assert_eq!(theirs(&flier).len(), 3, "{failure}");
            switch(&mut flier, failure, false);
            flier.fly(4.0);
            assert_eq!(theirs(&flier).len(), 3, "{failure}");
            if changes_again {
                flier.send(plan(insert("GOLF", 6.0)));
            } else {
                flier.fly(1.5);
            }
            let own = names(&flier.suite.fms.own);
            assert_eq!(own.len(), if changes_again { 6 } else { 5 });
            assert_eq!(theirs(&flier), own, "{failure}");
        }
    }
}

#[test]
fn a_plan_that_waits_at_it_is_gone_with_its_power_and_not_with_its_line() {
    for (failure, stays) in [
        ("navigator", false),
        ("navigator-link", true),
        ("navigator-setting", true),
        ("navigator-position", true),
    ] {
        let mut flier = Flier::touring();
        let offered = plan(offer(&flier));
        flier.send(offered);
        assert_eq!(waits(&flier), [false, true]);
        switch(&mut flier, failure, true);
        assert_eq!(waits(&flier), [false, stays], "{failure}");
        switch(&mut flier, failure, false);
        flier.fly(6.0);
        assert_eq!(waits(&flier), [false, stays], "{failure}");
        let answer = at_navigator(PlanCommand::Answer(Answer::Activate));
        let expected = if stays {
            Ok(())
        } else {
            Err(Refusal::NoSuchPlan)
        };
        assert_eq!(flier.ask(answer), expected, "{failure}");
        let first = if stays { "KTST" } else { "VPBRG" };
        assert_eq!(theirs(&flier)[0], first, "{failure}");
    }
}

/// It comes in at the display while that steers, and goes to the navigator with the lead.
#[test]
fn a_plan_offered_during_the_loss_waits_for_the_navigator_to_steer() {
    for failure in ["navigator", "navigator-link"] {
        let mut flier = Flier::touring();
        switch(&mut flier, failure, true);
        let offered = plan(offer(&flier));
        flier.send(offered);
        let waiting = flier.suite.fms.received.clone();
        assert!(waiting.is_some());
        flier.fly(2.0);
        switch(&mut flier, failure, false);
        flier.fly(4.5);
        assert_eq!(waits(&flier), [true, false], "{failure}");
        flier.fly(1.0);
        assert_eq!(waits(&flier), [false, true], "{failure}");
        let navigator = &flier.suite.fms.navigator;
        assert_eq!(navigator.received, waiting, "{failure}");
        let told = NavigatorMessage::PlanReceived;
        assert!(navigator.unread && navigator.messages.contains(&told));
    }
}
