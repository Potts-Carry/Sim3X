//! What the course needle and the bearing pointers are given.

use super::*;
use crate::demo::LOCALIZER_KHZ;
use crate::earth::LatLon;
use crate::navdata::ApproachGuidance;
use crate::suite::fms::{NavigatorCommand, PlanEdit, StoredCommand};
use crate::suite::nav::{Bearing, VerticalKind};
use alloc::boxed::Box;

/// Off the first receiver's station, with the needle on it.
fn tuned(khz: u32, at: LatLon) -> Flier {
    let mut flier = Flier::at(180.0, 25.0, 0.0);
    flier.at = at;
    let station = RadioCommand::Active(TunerId::Nav(0), khz);
    flier.send(Command::Radio(station));
    flier.send(Command::Nav(NavCommand::Source(NavSource::Vloc(0))));
    flier.send(Command::Nav(NavCommand::Bearing(0, BearingSource::Vloc(0))));
    flier.fly(0.05);
    flier
}

fn load(key: &str, activate: bool) -> PlanCommand {
    PlanCommand::Load {
        airport: "KTST".to_owned(),
        key: key.to_owned(),
        transition: None,
        activate,
    }
}

#[test]
fn a_range_has_ten_degrees_from_the_middle_to_the_edge() {
    let mut flier = tuned(VOR_KHZ, FIELD.moved(180.0, 25.0));
    flier.send(Command::Select(Select::CentreCourse));
    flier.fly(0.05);
    let right = |flier: &Flier| flier.suite.nav.cdi.right.unwrap();
    let centred = right(&flier);
    for (turned, moved) in [(10, 1.0), (-5, -0.5)] {
        flier.send(Command::Select(Select::TurnCourse(turned)));
        flier.fly(0.05);
        let now = right(&flier) - centred;
        assert!(
            (now.abs() - f64::abs(moved)).abs() < 0.01,
            "{turned}: {now}"
        );
        flier.send(Command::Select(Select::TurnCourse(-turned)));
        flier.fly(0.05);
    }
}

#[test]
fn a_localizer_has_two_and_a_half_degrees_from_the_middle_to_the_edge() {
    let antenna = FIELD.moved(90.0, 0.7);
    for (off_deg, wanted) in [(2.5, 1.0), (-2.5, -1.0), (1.25, 0.5), (0.0, 0.0)] {
        // North of a course that leads east, the course lies on the right.
        let flier = tuned(LOCALIZER_KHZ, antenna.moved(270.0 + off_deg, 12.0));
        let right = flier.suite.nav.cdi.right.unwrap();
        assert!((right - wanted).abs() < 0.02, "{off_deg}: {right}");
    }
}

#[test]
fn a_localizer_has_no_bearing_and_says_what_it_is() {
    let flier = tuned(LOCALIZER_KHZ, FIELD.moved(270.0, 12.0));
    let window = &flier.suite.nav.bearings[0];
    assert_eq!((window.ident.as_str(), window.bearing_deg), ("ILS", None));
    assert_eq!(window.distance_nm, None);
}

#[test]
fn the_pointer_to_the_waypoint_needs_a_plan() {
    let mut flier = Flier::at(270.0, 20.0, 90.0);
    flier.send(Command::Nav(NavCommand::Bearing(0, BearingSource::Gps)));
    flier.fly(0.2);
    assert_eq!(flier.suite.nav.bearings[0], Bearing::default());
    let field = point("KTST", PointKind::Airport, 0.0, 0.0);
    let direct = PlanCommand::DirectTo(Box::new(field), None);
    flier.send(Command::Plan(direct));
    flier.fly(0.2);
    let window = &flier.suite.nav.bearings[0];
    // Due east is 101 magnetic with eleven degrees of west variation.
    assert!((window.bearing_deg.unwrap() - 101.0).abs() < 0.5);
    assert_eq!(window.ident, "KTST");
}

#[test]
fn a_pointer_leads_to_the_best_airport_of_a_glide() {
    let mut flier = Flier::touring();
    flier.send(Command::Nav(NavCommand::Bearing(
        1,
        BearingSource::BestAirport,
    )));
    flier.fly(12.0);
    let best = flier.suite.glide.best.clone().unwrap();
    let window = &flier.suite.nav.bearings[1];
    assert_eq!(window.ident, best.ident);
    let here = flier.at.course_deg(best.at) - flier.suite.flight.variation_deg;
    let off = crate::earth::wrap_180(window.bearing_deg.unwrap() - here);
    assert!(off.abs() < 1.0, "{off}");
    // Out of reach of every airport there is none.
    flier.altitude_ft = 800.0;
    flier.fly(12.0);
    assert_eq!(flier.suite.glide.best, None);
    assert_eq!(flier.suite.nav.bearings[1], Bearing::default());
}

#[test]
fn an_approach_is_named_by_the_guidance_it_gives() {
    let table = [
        (ApproachGuidance::Lpv, "LPV", true),
        (ApproachGuidance::LnavVnav, "L/VNAV", true),
        (ApproachGuidance::LnavPlusV, "LNAV+V", true),
        (ApproachGuidance::LpPlusV, "LP+V", true),
        (ApproachGuidance::Lp, "LP", false),
        (ApproachGuidance::Lnav, "LNAV", false),
    ];
    for (guidance, name, has_path) in table {
        let mut flier = Flier::at(270.0, 7.5, 90.0);
        flier.altitude_ft = 2_300.0;
        // No glide slope is heard that could be shown ahead of time.
        let silent = RadioCommand::Active(TunerId::Nav(0), 109_000);
        flier.send(Command::Radio(silent));
        flier.send(Command::Plan(load("R09", true)));
        let loaded = &mut flier.suite.fms.navigator.flown.plan.procedures;
        loaded[0].guidance = guidance;
        flier.fly(0.2);
        assert_eq!(flier.suite.fms.phase_label(), name);
        let vertical = flier.suite.nav.vdi.map(|path| path.kind);
        let wanted = has_path.then_some(VerticalKind::Glidepath);
        assert_eq!(vertical, wanted, "{name}");
    }
}

#[test]
fn an_approach_saved_with_a_plan_is_loaded_and_not_flown_with_it() {
    let mut flier = Flier::at(270.0, 24.0, 90.0);
    for (ident, nm) in [("ALPHA", 30.0), ("BRAVO", 20.0), ("KTST", 0.0)] {
        let point = Box::new(point(ident, PointKind::Airport, 270.0, nm));
        let insert = PlanEdit::Insert(usize::MAX, point);
        flier.send(Command::Plan(PlanCommand::Edit(insert)));
    }
    flier.send(Command::Plan(load("R09", false)));
    let save = PlanCommand::Stored(StoredCommand::Save(None));
    flier.ask(Command::Plan(save)).unwrap();
    // At the navigator, which flies approaches, and on the display, which does not.
    let fly = PlanCommand::Stored(StoredCommand::Activate(0));
    flier.send(Command::Plan(PlanCommand::Clear));
    let there = Command::Navigator(NavigatorCommand::Plan(fly.clone()));
    flier.ask(there).unwrap();
    flier.fly(0.2);
    let fms = &flier.suite.fms;
    assert!(fms.approach().is_some() && !fms.approach_active());
    let own = PlanCommand::Source(crate::suite::fms::PlanSource::Internal);
    flier.send(Command::Plan(own));
    flier.ask(Command::Plan(fly)).unwrap();
    flier.fly(0.2);
    let fms = &flier.suite.fms;
    assert!(fms.approach().is_some() && !fms.approach_active());
}
