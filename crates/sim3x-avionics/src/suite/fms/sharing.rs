//! What passes between the display's own plan and that of the external navigator.

use serde::{Deserialize, Serialize};

use crate::navdata::{FixRole, NavDb};
use crate::refusal::{PlanRefusal, Refusal};
use crate::sensed::NavigatorLink;

use super::steering::{Health, Steering};
use super::{
    Answer, FlightPlan, Fms, Here, LegKind, Navigation, PlanPoint, PlanSource, PointOrigin,
};

/// How far the navigator is behind the display's own plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub(super) enum Apart {
    /// It has what the pilot last made of it.
    #[default]
    InStep,
    /// It has not the plan as the pilot changed it.
    Plan,
    /// The pilot flies another leg, which is never sent.
    Leg,
}

impl FlightPlan {
    /// The plan as the display's own receiver can fly it: its procedures are a row of
    /// waypoints and its altitudes are gone.
    fn converted(&self) -> Self {
        let plain = |p: &PlanPoint| PlanPoint {
            point: p.point.clone(),
            limit: None,
            role: FixRole::Enroute,
            origin: match &p.origin {
                PointOrigin::Procedure(_) => PointOrigin::Pilot,
                origin => origin.clone(),
            },
        };
        Self {
            points: self.points.iter().map(plain).collect(),
            procedures: alloc::vec::Vec::new(),
            ..self.clone()
        }
    }
}

impl Navigation {
    /// The navigator's plan as the display's `own` receiver flies it on, along the same leg.
    fn handed_to(&self, own: &Self) -> Self {
        if own.flies_procedures {
            return Self {
                source: own.source,
                ..self.clone()
            };
        }
        let plan = self.plan.converted();
        let mut leg = self.leg.clone();
        if let Some(leg) = &mut leg {
            if let LegKind::Vectors(index) = leg.kind {
                leg.kind = LegKind::Plan(index);
            }
            leg.to = match leg.kind {
                LegKind::DirectTo => PlanPoint::new(leg.to.point.clone()),
                LegKind::Plan(index) | LegKind::DirectToPlan(index) | LegKind::Vectors(index) => {
                    plan.points.get(index).unwrap_or(&leg.to).clone()
                }
            };
        }
        Self {
            plan,
            leg,
            sequence: self.sequence,
            ..own.emptied()
        }
    }

    /// Goes on with the plan of `other`: along the leg to the same point if that is in it,
    /// else along the leg `other` flies.
    fn take(&mut self, other: &Self, here: Here) {
        let was_flying = self.active_index();
        let flown = was_flying.and_then(|index| self.plan.points.get(index).cloned());
        self.plan = other.plan.clone();
        let stays = flown.as_ref().is_some_and(|end| {
            let mut points = self.plan.points.iter();
            points.any(|p| p.point.ident == end.point.ident && p.role == end.role)
        });
        if stays {
            self.rejoin(flown.as_ref(), was_flying, here);
        } else {
            let next = other.active_index().unwrap_or(1);
            self.fly_leg(next.min(self.plan.points.len().saturating_sub(1)), here.at);
        }
        self.final_path = other.final_path;
    }

    /// There is nothing to fly.
    fn is_idle(&self) -> bool {
        self.leg.is_none() && self.plan.points.is_empty()
    }
}

impl Fms {
    /// Lets the navigator steer that can, after the external one has been heard.
    pub(super) fn follow(&mut self, here: Here) {
        if self.navigator.health == Health::Working {
            self.catch_up(here);
        }
        let went_on = self.apart != Apart::InStep;
        self.steer(self.steering.follow(self.navigator.health, went_on), here);
    }

    /// Lets the navigator steer that the pilot chooses.
    pub(super) fn choose(&mut self, source: PlanSource, here: Here) -> Result<(), Refusal> {
        let next = self
            .steering
            .choose(source, self.navigator.health, self.fitted)?;
        self.steer(next, here);
        Ok(())
    }

    fn steer(&mut self, next: Steering, here: Here) {
        match (core::mem::replace(&mut self.steering, next), next) {
            (Steering::External, Steering::Internal | Steering::Reverted) => {
                if !self.navigator.flown.is_idle() {
                    self.own = self.navigator.flown.handed_to(&self.own);
                } else if next == Steering::Reverted {
                    // Nothing was flown, and nothing is begun without the pilot.
                    self.own.leg = None;
                } else {
                    self.own.resume(here.at);
                }
                self.apart = Apart::InStep;
            }
            (Steering::Internal | Steering::Reverted, Steering::External) => {
                self.apart = Apart::InStep;
                // What waits for an answer goes to the unit that will fly it.
                if let Some(plan) = self.received.take() {
                    self.navigator.receive(plan);
                }
            }
            _ => {}
        }
    }

    /// The navigator hears the display.
    fn reaches_navigator(&self) -> bool {
        self.navigator.link == NavigatorLink::Working
    }

    /// After the pilot has changed the display's own plan, or how it is flown, from what it
    /// `was`: only plans of more than one point are shared, and never a leg by itself.
    pub(super) fn changed_from(&mut self, was: &Navigation, here: Here) {
        if self.own.plan != was.plan {
            self.apart = Apart::Plan;
            self.catch_up(here);
        } else if self.own.leg != was.leg || self.own.obs_deg() != was.obs_deg() {
            self.leg_changed();
        }
    }

    /// The pilot flies another leg of the display's own plan, or another course.
    pub(super) const fn leg_changed(&mut self) {
        self.apart = Apart::Leg;
    }

    /// Sends the navigator the plan it has not, when plans are shared.
    pub(super) fn catch_up(&mut self, here: Here) {
        let shares = self.crossfill && self.own.plan.points.len() > 1;
        if self.apart == Apart::Plan && shares && self.reaches_navigator() {
            self.navigator.flown.take(&self.own, here);
            self.apart = Apart::InStep;
        }
    }

    /// Sends the navigator the display's own plan because the pilot says so.
    pub(super) fn send(&mut self, here: Here) -> Result<(), Refusal> {
        if self.own.plan.points.is_empty() {
            return Err(Refusal::NoSuchPlan);
        }
        if !self.reaches_navigator() {
            return Err(PlanRefusal::NavigatorLost.into());
        }
        self.navigator.flown.take(&self.own, here);
        if self.apart == Apart::Plan {
            self.apart = Apart::InStep;
        }
        Ok(())
    }

    /// A plan comes in from outside, for the unit that steers, with as many points as there
    /// is room for.
    pub(super) fn receive(&mut self, mut plan: alloc::boxed::Box<FlightPlan>) {
        plan.cut_to_length();
        match self.steering.source() {
            PlanSource::Navigator => self.navigator.receive(plan),
            PlanSource::Internal => self.received = Some(plan),
        }
    }

    /// The pilot's answer to a plan that has come in to `unit`.
    pub(super) fn answer(
        &mut self,
        unit: PlanSource,
        answer: Answer,
        here: Here,
        db: &dyn NavDb,
    ) -> Result<(), Refusal> {
        let waiting = match unit {
            PlanSource::Navigator => &mut self.navigator.received,
            PlanSource::Internal => &mut self.received,
        };
        let plan = waiting.take().ok_or(Refusal::NoSuchPlan)?;
        match answer {
            Answer::Ignore => {}
            Answer::Store => self.keep(*plan)?,
            Answer::Activate => self.activate(unit, *plan, here, db),
        }
        Ok(())
    }

    /// Makes `plan` the active one of `unit`, with its procedures as the present database
    /// has them. An approach in it is loaded, not flown to.
    pub(super) fn activate(
        &mut self,
        unit: PlanSource,
        plan: FlightPlan,
        here: Here,
        db: &dyn NavDb,
    ) {
        let mut fresh = self.unit(unit).emptied();
        fresh.plan = plan;
        fresh.plan.look_up_again(db);
        fresh.settle(None, None, here, db);
        *self.unit_mut(unit) = fresh;
    }
}
