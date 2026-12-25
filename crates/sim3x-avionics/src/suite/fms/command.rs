//! What the pilot can do to the flight plan, to the plans in memory and to waypoints.

use alloc::boxed::Box;
use alloc::string::String;
use serde::{Deserialize, Serialize};

use crate::earth::LatLon;
use crate::navdata::{AltitudeLimit, NavDb, NavPoint, ProcedureKind};
use crate::refusal::{PlanRefusal, Refusal};
use crate::suite::beside::Beside;

use super::{
    ActiveLeg, CardCommand, CdiScale, FlightPlan, Fms, LegKind, Navigation, PlanChange, PlanLeg,
    PlanRequest, PlanSource, Transition, WidestScale,
};

/// A change to a plan, the active one or one in memory.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum PlanEdit {
    /// Puts a point before the plan's point at the index, or at its end.
    Insert(usize, Box<NavPoint>),
    /// Puts the points of an airway after the plan's point at the index, to its exit.
    InsertAirway {
        /// The point the airway is joined at.
        index: usize,
        /// The airway.
        route: String,
        /// The point it is left at.
        exit: String,
    },
    /// Takes a point out.
    Remove(usize),
    /// Moves a point to another place.
    Move(usize, usize),
    /// Puts an altitude on a point, or takes it off.
    Limit(usize, Option<AltitudeLimit>),
    /// Takes the procedure of a kind out.
    RemoveProcedure(ProcedureKind),
    /// Turns the plan round.
    Invert,
    /// Names the plan, or lets its ends name it.
    Name(Option<String>),
    /// Sets the fuel flow it is worked out with, gallons an hour.
    Fuel(Option<f64>),
    /// Sets the speed it is worked out with, knots.
    Speed(Option<f64>),
}

/// Something the pilot does to the plans in memory.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum StoredCommand {
    /// Starts an empty plan at the end of the list.
    New,
    /// Copies the active plan into memory, under a name if one is given.
    Save(Option<String>),
    /// Makes a copy of a plan the active one.
    Activate(usize),
    /// Changes a plan.
    Edit(usize, PlanEdit),
    /// Loads a procedure into a plan.
    Load {
        /// The plan.
        index: usize,
        /// The procedure's airport.
        airport: String,
        /// The database's name for it.
        key: String,
        /// The transition; none is vectors to final.
        transition: Option<String>,
    },
    /// Copies a plan to the end of the list.
    Copy(usize),
    /// Takes a plan out of memory.
    Delete(usize),
    /// Takes every plan out of memory.
    DeleteAll,
}

/// Something the pilot does to the waypoints in memory.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum UserCommand {
    /// Stores a waypoint, replacing one of the same name.
    Store(Box<NavPoint>),
    /// Changes the waypoint of a name, in the plans it is in too.
    Change(String, Box<NavPoint>),
    /// Takes the waypoint of a name out.
    Delete(String),
}

/// Something the pilot does to the flight plan.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum PlanCommand {
    /// Changes the active plan.
    Edit(PlanEdit),
    /// Stops navigating and takes the active plan away.
    Clear,
    /// Replaces the whole plan.
    Replace(Box<FlightPlan>),
    /// Flies the leg at the index.
    ActivateLeg(usize),
    /// Flies direct to a point, on a magnetic course when one is given.
    DirectTo(Box<NavPoint>, Option<f64>),
    /// Ends direct-to navigation and rejoins the plan.
    CancelDirect,
    /// Loads a procedure, and starts it at once when `activate`.
    Load {
        /// Its airport.
        airport: String,
        /// The database's name for it.
        key: String,
        /// The transition; none is vectors to final.
        transition: Option<String>,
        /// Fly it now.
        activate: bool,
    },
    /// Flies the loaded approach from its first fix.
    ActivateApproach,
    /// Flies the final course, intercepted from vectors.
    VectorsToFinal,
    /// Flies the missed approach.
    MissedApproach,
    /// Holds a magnetic course through the active point, or releases it.
    Obs(Option<f64>),
    /// Stops the plan on the active leg, which is flown on beyond its end.
    Suspend,
    /// Lets a plan go on that waits for the pilot.
    Resume,
    /// Works on the plans in memory.
    Stored(StoredCommand),
    /// Works on the waypoints in memory.
    User(UserCommand),
    /// Works the memory card.
    Card(CardCommand),
    /// Chooses the navigator that steers.
    Source(PlanSource),
    /// Chooses the deviation scale.
    Scale(CdiScale),
    /// Chooses when a leg gives way to the next.
    SetTransition(Transition),
    /// Sends every change of the display's own plan to the external navigator, or does not.
    Crossfill(bool),
    /// Sends the display's own plan to the external navigator now.
    Send,
    /// A plan comes in from outside, from a tablet: the pilot is asked what to do with it.
    Receive(Box<FlightPlan>),
    /// Answers for the plan that came in.
    Answer(Answer),
}

/// What the pilot does with a plan that has come in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Answer {
    /// Throws it away.
    Ignore,
    /// Keeps it in memory.
    Store,
    /// Flies it, without keeping it.
    Activate,
}

/// Something the crew does at the external navigator's own controls.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum NavigatorCommand {
    /// Works on its flight plan, whichever navigator steers.
    Plan(PlanCommand),
    /// Has read its messages.
    ReadMessages,
    /// Sets the widest full scale of the needle.
    Scale(WidestScale),
}

impl PlanEdit {
    fn is_sound(&self) -> bool {
        match self {
            Self::Insert(_, point) => point.at.is_on_earth(),
            Self::Fuel(Some(value)) | Self::Speed(Some(value)) => {
                value.is_finite() && (1.0..1_000.0).contains(value)
            }
            _ => true,
        }
    }
}

impl PlanCommand {
    /// It changes what the unit flies, or which unit steers. The others work on what is kept
    /// beside the active plan and on how it is flown.
    pub(in crate::suite) const fn changes_way(&self) -> bool {
        match self {
            Self::Edit(_)
            | Self::Clear
            | Self::Replace(_)
            | Self::ActivateLeg(_)
            | Self::DirectTo(..)
            | Self::CancelDirect
            | Self::Load { .. }
            | Self::ActivateApproach
            | Self::VectorsToFinal
            | Self::MissedApproach
            | Self::Obs(_)
            | Self::Suspend
            | Self::Resume
            | Self::Stored(StoredCommand::Activate(_))
            | Self::Source(PlanSource::Internal)
            | Self::Send
            | Self::Answer(Answer::Activate) => true,
            Self::Stored(_)
            | Self::User(_)
            | Self::Card(_)
            | Self::Source(PlanSource::Navigator)
            | Self::Scale(_)
            | Self::SetTransition(_)
            | Self::Crossfill(_)
            | Self::Receive(_)
            | Self::Answer(Answer::Ignore | Answer::Store) => false,
        }
    }

    /// Its places are on the Earth and its values are numbers: it may come over a network.
    fn is_sound(&self) -> bool {
        match self {
            Self::Edit(edit) | Self::Stored(StoredCommand::Edit(_, edit)) => edit.is_sound(),
            Self::User(UserCommand::Store(point) | UserCommand::Change(_, point))
            | Self::DirectTo(point, None) => point.at.is_on_earth(),
            Self::DirectTo(point, Some(course)) => point.at.is_on_earth() && course.is_finite(),
            Self::Obs(Some(course)) => course.is_finite(),
            Self::Replace(plan) | Self::Receive(plan) => plan.legs.iter().all(PlanLeg::is_sound),
            _ => true,
        }
    }
}

/// Where the aircraft is and which way north is there.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Here {
    /// Where it is, while there is a position.
    pub at: Option<LatLon>,
    /// How far magnetic north is east of true north there, degrees.
    pub variation_deg: f64,
}

impl Navigation {
    /// Does `change` to the plan it flies, or tells why it cannot be done and leaves it as it
    /// was.
    pub(super) fn work(
        &mut self,
        change: PlanChange,
        here: Here,
        db: &dyn NavDb,
    ) -> Result<(), Refusal> {
        match change {
            PlanChange::Edit(edit) => return self.change(here, db, |plan| plan.edit(edit, db)),
            PlanChange::Clear => *self = self.emptied(),
            PlanChange::Replace(plan) => {
                return self.change(here, db, |old| {
                    *old = *plan;
                    old.checked()
                });
            }
            PlanChange::ActivateLeg(index) => {
                let legs = &self.plan.legs;
                legs.get(index).ok_or(Refusal::NoSuchWaypoint)?;
                self.fly_leg(index, here.at);
            }
            PlanChange::DirectTo(point, course) => return self.direct_to(*point, course, here),
            PlanChange::CancelDirect => self.cancel_direct(here),
            PlanChange::Load {
                airport,
                key,
                transition,
                activate,
            } => return self.load((airport, key, transition), activate, here, db),
            PlanChange::ActivateApproach => return self.activate_approach(here),
            PlanChange::VectorsToFinal => return self.vectors_to_final(),
            PlanChange::MissedApproach => return self.fly_missed(here.at),
            PlanChange::Obs(Some(course)) => return self.hold_course(course),
            PlanChange::Obs(None) => self.release_course(here),
            PlanChange::Suspend => return self.suspend(),
            PlanChange::Resume => return self.fly_on(here),
        }
        Ok(())
    }
}

impl Fms {
    /// A waypoint entered into a plan is among the recent ones.
    pub(super) fn remember_entered(&mut self, edit: &PlanEdit) {
        if let PlanEdit::Insert(_, point) = edit {
            self.remember(point);
        }
    }

    /// Does `command` to the plan that steers, or tells why it cannot be done. The caller
    /// keeps the plan that was when it cannot.
    pub(in crate::suite) fn command(
        &mut self,
        command: PlanCommand,
        here: Here,
        db: &dyn NavDb,
        beside: &mut dyn Beside,
    ) -> Result<(), Refusal> {
        self.command_unit(self.steering.source(), command, here, db, beside)
    }

    /// Does what the crew does at the external navigator's own controls.
    pub(in crate::suite) fn command_navigator(
        &mut self,
        command: NavigatorCommand,
        variation_deg: f64,
        db: &dyn NavDb,
        beside: &mut dyn Beside,
    ) -> Result<(), Refusal> {
        if !self.navigator.is_on() {
            return Err(PlanRefusal::NavigatorOff.into());
        }
        let here = self.navigator.here(variation_deg);
        let request = match command {
            NavigatorCommand::Plan(command) => {
                return self.command_unit(PlanSource::Navigator, command, here, db, beside);
            }
            NavigatorCommand::ReadMessages => PlanRequest::ReadMessages,
            NavigatorCommand::Scale(widest) => PlanRequest::Scale(widest),
        };
        self.navigator.ask(request, here, beside)
    }

    fn command_unit(
        &mut self,
        unit: PlanSource,
        command: PlanCommand,
        here: Here,
        db: &dyn NavDb,
        beside: &mut dyn Beside,
    ) -> Result<(), Refusal> {
        if !command.is_sound() {
            return Err(Refusal::ValueOutOfRange);
        }
        let was = self.unit(unit).clone();
        self.work(unit, command, here, db, beside)?;
        self.remember_direct(unit, was.leg.as_ref());
        // Only what the pilot does to the plan the display flies by itself is shared.
        if unit == PlanSource::Internal && self.steering.source() == unit {
            self.changed_from(&was, here, beside);
        }
        Ok(())
    }

    /// Holds a magnetic course through the active point, where one is held already.
    pub(in crate::suite) fn turn_held_course(
        &mut self,
        turned: impl FnOnce(f64) -> f64,
        here: Here,
        db: &dyn NavDb,
        beside: &mut dyn Beside,
    ) -> Result<(), Refusal> {
        let held = self.obs_deg().ok_or(Refusal::NoReference)?;
        let unit = self.steering.source();
        self.change_unit(unit, PlanChange::Obs(Some(turned(held))), here, db, beside)?;
        if unit == PlanSource::Internal {
            self.leg_changed();
        }
        Ok(())
    }

    /// Flies the missed approach of the approach in the plan that steers.
    pub(in crate::suite) fn fly_missed(
        &mut self,
        here: Here,
        db: &dyn NavDb,
        beside: &mut dyn Beside,
    ) -> Result<(), Refusal> {
        let unit = self.steering.source();
        self.change_unit(unit, PlanChange::MissedApproach, here, db, beside)
    }

    /// Has one of the two navigators do `change`.
    fn change_unit(
        &mut self,
        unit: PlanSource,
        change: PlanChange,
        here: Here,
        db: &dyn NavDb,
        beside: &mut dyn Beside,
    ) -> Result<(), Refusal> {
        match unit {
            PlanSource::Navigator => {
                let request = PlanRequest::Change(&change, db);
                self.navigator.ask(request, here, beside)
            }
            PlanSource::Internal => self.own.work(change, here, db),
        }
    }

    /// A point newly flown to by itself is among the recent ones.
    pub(super) fn remember_direct(&mut self, unit: PlanSource, before: Option<&ActiveLeg>) {
        let leg = self.unit(unit).leg.as_ref();
        let direct =
            leg.filter(|leg| Some(*leg) != before && !matches!(leg.kind, LegKind::Plan(_)));
        if let Some(point) = direct.and_then(|leg| leg.to.point().cloned()) {
            self.remember(&point);
        }
    }

    fn work(
        &mut self,
        unit: PlanSource,
        command: PlanCommand,
        here: Here,
        db: &dyn NavDb,
        beside: &mut dyn Beside,
    ) -> Result<(), Refusal> {
        if let PlanCommand::Edit(edit) = &command {
            self.remember_entered(edit);
        }
        let change = match command {
            PlanCommand::Edit(edit) => PlanChange::Edit(edit),
            PlanCommand::Clear => PlanChange::Clear,
            PlanCommand::Replace(plan) => PlanChange::Replace(plan),
            PlanCommand::ActivateLeg(index) => PlanChange::ActivateLeg(index),
            PlanCommand::DirectTo(point, course) => PlanChange::DirectTo(point, course),
            PlanCommand::CancelDirect => PlanChange::CancelDirect,
            PlanCommand::Load {
                airport,
                key,
                transition,
                activate,
            } => PlanChange::Load {
                airport,
                key,
                transition,
                activate,
            },
            PlanCommand::ActivateApproach => PlanChange::ActivateApproach,
            PlanCommand::VectorsToFinal => PlanChange::VectorsToFinal,
            PlanCommand::MissedApproach => PlanChange::MissedApproach,
            PlanCommand::Obs(course) => PlanChange::Obs(course),
            PlanCommand::Suspend => PlanChange::Suspend,
            PlanCommand::Resume => PlanChange::Resume,
            PlanCommand::Stored(stored) => {
                return self.stored_command(unit, stored, here, db, beside);
            }
            PlanCommand::User(user) => return self.user_command(user, here, beside),
            PlanCommand::Card(card) => return self.card_command(card, db),
            PlanCommand::Source(source) => return self.choose(source, here, beside),
            PlanCommand::Scale(scale) => {
                if unit == PlanSource::Navigator {
                    return Err(PlanRefusal::NavigatorScale.into());
                }
                self.scale = scale;
                return Ok(());
            }
            PlanCommand::SetTransition(transition) => {
                self.transition = transition;
                return Ok(());
            }
            PlanCommand::Crossfill(on) => {
                self.crossfill = on;
                if self.steering.source() == PlanSource::Internal {
                    self.catch_up(here, beside);
                }
                return Ok(());
            }
            PlanCommand::Send => return self.send(here, beside),
            PlanCommand::Receive(plan) => return self.receive(plan, here, beside),
            PlanCommand::Answer(answer) => return self.answer(unit, answer, here, db, beside),
        };
        self.change_unit(unit, change, here, db, beside)
    }
}
