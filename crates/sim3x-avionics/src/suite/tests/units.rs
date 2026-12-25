//! The units beside the display, lost and back again: what stays, what goes, and what the next
//! command finds. All of it is held as it is today, so that a change of how the units are
//! built is measured against it; what is to be otherwise one day says so.

mod copies;
mod display;
mod kept;
mod navigator;
mod radios;
mod transponder;

use super::*;
use crate::refusal::{PlanRefusal, Refusal};
use crate::suite::fms::{Navigation, NavigatorCommand, PlanEdit, PlanSource, Steering};
use alloc::boxed::Box;
use alloc::string::String;

/// Has the failure called `name` begin or end, as the next step finds it.
fn switch(flier: &mut Flier, name: &str, on: bool) {
    assert!(flier.failures.switch(name, on), "{name}");
    flier.fly(STEP_S);
}

fn ask(flier: &mut Flier, command: RadioCommand) -> Result<(), Refusal> {
    flier.ask(Command::Radio(command))
}

fn plan(command: PlanCommand) -> Command {
    Command::Plan(command)
}

fn at_navigator(command: PlanCommand) -> Command {
    Command::Navigator(NavigatorCommand::Plan(command))
}

/// Puts a waypoint called `ident`, `nm` west of the field, at the end of a plan.
fn insert(ident: &str, nm: f64) -> PlanCommand {
    let place = Box::new(point(ident, PointKind::Fix, 270.0, nm));
    PlanCommand::Edit(PlanEdit::Insert(usize::MAX, place))
}

/// Offers the plan that is flown, the other way round.
fn offer(flier: &Flier) -> PlanCommand {
    PlanCommand::Receive(Box::new(flier.suite.fms.plan.inverted()))
}

fn names(flown: &Navigation) -> Vec<String> {
    let legs = flown.plan.legs.iter();
    legs.map(|leg| leg.ident().to_owned()).collect()
}

/// A plan waits for an answer: at the display, and at the navigator.
fn waits(flier: &Flier) -> [bool; 2] {
    let fms = &flier.suite.fms;
    [fms.received.is_some(), fms.navigator.received.is_some()]
}
