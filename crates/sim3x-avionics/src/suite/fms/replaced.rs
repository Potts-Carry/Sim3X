//! What the navigators fly before the crew is led another way for a while.

use serde::{Deserialize, Serialize};

use crate::earth::LatLon;
use crate::navdata::{NavDb, NavPoint};
use crate::refusal::{PlanRefusal, Refusal};
use crate::suite::beside::Beside;

use super::memory::KeptPlan;
use super::sharing::Apart;
use super::{Fms, Here, Navigation, PlanRequest, PlanSource, Steering};

/// The plan of the external navigator with the leg that was flown, and which of the two
/// navigators steered. It is as much as the units keep without power: a course that was held
/// through a point is not in it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Replaced {
    navigator: KeptPlan,
    steering: Steering,
    apart: Apart,
}

impl Navigation {
    /// Flies `kept` again, along the leg that was flown then.
    pub(super) fn give_back(&mut self, kept: KeptPlan, db: &dyn NavDb) {
        let mut flown = self.emptied();
        (flown.plan, flown.leg) = (kept.plan, kept.leg);
        flown.final_path = flown.final_path_from(db);
        *self = flown;
    }

    /// Flies straight from `here` to the point it flies to.
    pub(super) fn fly_straight_on(&mut self, here: Option<LatLon>) {
        let to = self.leg.as_ref().map(|leg| leg.to.clone());
        if let Some((to, here)) = to.zip(here) {
            self.fly_direct(to, None, here);
        }
    }
}

impl Fms {
    /// What is flown now, to be given back later.
    pub(in crate::suite) fn flown_now(&self) -> Replaced {
        let flown = &self.navigator.flown;
        Replaced {
            navigator: KeptPlan {
                plan: flown.plan.clone(),
                leg: flown.leg.clone(),
            },
            steering: self.steering,
            apart: self.apart,
        }
    }

    /// Has both navigators fly again what they flew. The display's own plan was not touched
    /// and is not taken from the other.
    pub(in crate::suite) fn give_back(
        &mut self,
        replaced: &Replaced,
        here: Here,
        db: &dyn NavDb,
        beside: &mut dyn Beside,
    ) {
        let request = PlanRequest::GiveBack(&replaced.navigator, db);
        if self.navigator.ask(request, here, beside).is_ok() {
            self.steering = replaced.steering;
            self.apart = replaced.apart;
        }
    }

    /// Has the external navigator steer, and fly from where it is direct to `point` with the full
    /// scale of its needle held at `nm`. Its plan is gone then.
    pub(in crate::suite) fn lead_to(
        &mut self,
        point: &NavPoint,
        nm: f64,
        variation_deg: f64,
        beside: &mut dyn Beside,
    ) -> Result<(), Refusal> {
        if !self.navigator.is_on() {
            return Err(PlanRefusal::NavigatorOff.into());
        }
        if !point.at.is_on_earth() {
            return Err(Refusal::ValueOutOfRange);
        }
        let (health, fitted) = (self.navigator.health, self.fitted);
        let steers = self
            .steering
            .choose(PlanSource::Navigator, health, fitted)?;
        let here = self.navigator.here(variation_deg);
        let request = PlanRequest::LeadTo(point, nm);
        self.navigator.ask(request, here, beside)?;
        self.steer(steers, here, beside);
        self.remember_direct(PlanSource::Navigator, None);
        Ok(())
    }

    /// Has the external navigator fly straight from where it is to the point it flies to. The
    /// crew has chosen nothing new: the point is not one more among the recent ones.
    pub(in crate::suite) fn fly_straight_on(
        &mut self,
        variation_deg: f64,
        beside: &mut dyn Beside,
    ) {
        let here = self.navigator.here(variation_deg);
        let request = PlanRequest::FlyStraightOn;
        self.navigator.ask(request, here, beside).ok();
    }

    /// Lets the phase of flight set the scale again, also where the display has taken over
    /// what the external navigator flew.
    pub(in crate::suite) fn release_scale(&mut self, here: Here, beside: &mut dyn Beside) {
        let request = PlanRequest::ReleaseScale;
        self.navigator.ask(request, here, beside).ok();
        self.own.scale_nm = None;
    }

    /// The external navigator still holds a scale and can be asked to release it. It could not
    /// where the glide that wanted it ended over a broken line.
    pub(in crate::suite) fn holds_scale(&self) -> bool {
        self.navigator.flown.scale_nm.is_some() && self.reaches_navigator()
    }
}
