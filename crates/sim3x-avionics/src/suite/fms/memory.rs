//! What is kept of the flight plans and the waypoints while the power is off.

use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use super::sharing::Apart;
use super::{
    ActiveLeg, CdiScale, FlightPlan, Fms, Here, MAX_STORED, MAX_USER, Navigation, NavigatorUnit,
    PlanLeg, PlanSource, RECENT, Steering, Transition, WidestScale,
};
use crate::aircraft::Navigators;
use crate::earth::LatLon;
use crate::navdata::{NavDb, NavPoint};

/// Nearer to its last waypoint than this a flight plan has been flown, nautical miles.
const ARRIVED_NM: f64 = 2.0;

/// The active plan of one navigator without power.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct KeptPlan {
    /// The plan.
    pub plan: FlightPlan,
    /// The leg that was being flown.
    pub leg: Option<ActiveLeg>,
}

/// The flight plans and the waypoints of the units without power.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlanMemory {
    /// The display's own plan.
    pub own: KeptPlan,
    /// The external navigator's plan.
    pub navigator: KeptPlan,
    /// Stored plans.
    pub stored: Vec<FlightPlan>,
    /// Waypoints the pilot stored.
    pub user_points: Vec<NavPoint>,
    /// Points used lately, latest first.
    pub recent: Vec<NavPoint>,
    /// Which navigator the pilot has chosen.
    pub source: PlanSource,
    /// The display's own plan is shared with the navigator.
    pub crossfill: bool,
    /// The pilot's choice of deviation scale.
    pub scale: CdiScale,
    /// When a leg gives way to the next.
    pub transition: Transition,
    /// The widest full scale of the external navigator.
    pub widest: WidestScale,
}

impl FlightPlan {
    /// The figures in it can be navigated by.
    fn is_sound(&self) -> bool {
        let known = |value: Option<f64>| value.is_none_or(f64::is_finite);
        self.checked().is_ok()
            && self.legs.iter().all(PlanLeg::is_sound)
            && known(self.fuel_gph)
            && known(self.speed_kt)
    }
}

impl KeptPlan {
    fn sound(self) -> Self {
        if !self.plan.is_sound() {
            return Self::default();
        }
        let sound = |leg: &ActiveLeg| leg.from.is_none_or(LatLon::is_on_earth) && leg.to.is_sound();
        Self {
            leg: self.leg.filter(sound),
            ..self
        }
    }
}

impl PlanMemory {
    /// Without what no unit has written: the memory is a file that anything may have
    /// happened to.
    fn sound(mut self) -> Self {
        let on_earth = |point: &NavPoint| point.at.is_on_earth();
        self.user_points.retain(on_earth);
        self.user_points.truncate(MAX_USER);
        self.recent.retain(on_earth);
        self.recent.truncate(RECENT);
        self.stored.retain(FlightPlan::is_sound);
        self.stored.truncate(MAX_STORED);
        self.own = self.own.sound();
        self.navigator = self.navigator.sound();
        self
    }
}

impl Navigation {
    /// What is kept of it when the power goes with the aircraft on the ground at `landed`.
    /// A plan that has been flown to its end is not.
    fn kept(&self, landed: Option<LatLon>) -> KeptPlan {
        let end = self.leg.as_ref().and_then(|leg| leg.to.place());
        let near = landed
            .zip(end)
            .is_some_and(|(here, end)| here.distance_nm(end) < ARRIVED_NM);
        if near && self.landing() == Some(0) {
            return KeptPlan::default();
        }
        KeptPlan {
            plan: self.plan.clone(),
            leg: self.leg.clone(),
        }
    }

    /// Takes the procedures of its plan as the present database has them. Tells whether one
    /// is no longer in it.
    fn look_up_again(&mut self, db: &dyn NavDb) -> bool {
        let was_flying = self.active_index();
        let end = was_flying.and_then(|index| self.plan.legs.get(index).cloned());
        let legs = self.plan.legs.clone();
        let lost = self.plan.look_up_again(db);
        let nowhere = Here {
            at: None,
            variation_deg: 0.0,
        };
        if self.plan.legs == legs {
            // The leg stands as it was flown, from where it was begun.
            self.final_path = self.final_path_from(db);
        } else {
            self.settle(end.as_ref(), was_flying, nowhere, db);
        }
        lost
    }
}

impl Fms {
    /// What is kept when the power goes, with the aircraft on the ground at `landed` if it
    /// is on the ground.
    pub(in crate::suite) fn memory(&self, landed: Option<LatLon>) -> PlanMemory {
        PlanMemory {
            own: self.own.kept(landed),
            navigator: self.navigator.flown.kept(landed),
            stored: self.stored.clone(),
            user_points: self.user_points.clone(),
            recent: self.recent.clone(),
            // A navigator that has failed is chosen still, unless the pilot has gone on
            // with the display's own plan.
            source: match self.steering {
                Steering::Internal => PlanSource::Internal,
                Steering::Reverted if self.apart != Apart::InStep => PlanSource::Internal,
                Steering::External | Steering::Reverted => PlanSource::Navigator,
            },
            crossfill: self.crossfill,
            scale: self.scale,
            transition: self.transition,
            widest: self.navigator.widest,
        }
    }

    /// Goes on from what was kept, as it was kept.
    pub(in crate::suite) fn remembering(fitted: Navigators, memory: PlanMemory) -> Self {
        let memory = memory.sound();
        let unit = |source, kept: KeptPlan| Navigation {
            plan: kept.plan,
            leg: kept.leg,
            ..Navigation::of(source, fitted)
        };
        Self {
            own: unit(PlanSource::Internal, memory.own),
            navigator: NavigatorUnit::with(
                unit(PlanSource::Navigator, memory.navigator),
                memory.widest,
            ),
            steering: Steering::first(memory.source, fitted),
            crossfill: memory.crossfill,
            stored: memory.stored,
            user_points: memory.user_points,
            recent: memory.recent,
            scale: memory.scale,
            transition: memory.transition,
            ..Self::fitted(fitted)
        }
    }

    /// Takes the procedures of all plans as the present database has them. Tells whether one
    /// is no longer in it: it is no longer in the plans either.
    pub(in crate::suite) fn look_up_again(&mut self, db: &dyn NavDb) -> bool {
        let mut lost = self.own.look_up_again(db);
        lost |= self.navigator.flown.look_up_again(db);
        for plan in &mut self.stored {
            lost |= plan.look_up_again(db);
        }
        lost
    }
}
