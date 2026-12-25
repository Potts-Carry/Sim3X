//! What is kept of the flight plans and the waypoints while the power is off.

use alloc::vec::Vec;

use serde::{Deserialize, Serialize};

use super::sharing::Apart;
use super::{
    ActiveLeg, CdiScale, FlightPlan, Fms, Here, MAX_STORED, MAX_USER, Navigation, NavigatorUnit,
    PlanSource, RECENT, Steering, Transition,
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
}

impl FlightPlan {
    /// The figures in it can be navigated by.
    fn is_sound(&self) -> bool {
        let known = |value: Option<f64>| value.is_none_or(f64::is_finite);
        self.checked().is_ok()
            && self.points.iter().all(|p| p.point.at.is_on_earth())
            && known(self.fuel_gph)
            && known(self.speed_kt)
    }
}

impl KeptPlan {
    fn sound(self) -> Self {
        if !self.plan.is_sound() {
            return Self::default();
        }
        let sound = |leg: &ActiveLeg| leg.from.is_on_earth() && leg.to.point.at.is_on_earth();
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
        let end = self.leg.as_ref().map(|leg| leg.to.point.at);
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

    /// Goes on from what was `kept`, with the procedures as the present database has them.
    /// Tells whether one is no longer in it.
    fn remembering(unit: Self, kept: KeptPlan, db: &dyn NavDb) -> (Self, bool) {
        let mut flown = Self {
            plan: kept.plan,
            leg: kept.leg,
            ..unit
        };
        let was_flying = flown.active_index();
        let end = was_flying.and_then(|index| flown.plan.points.get(index).cloned());
        let points = flown.plan.points.clone();
        let lost = flown.plan.look_up_again(db);
        let nowhere = Here {
            at: None,
            variation_deg: 0.0,
        };
        if flown.plan.points == points {
            // The leg stands as it was flown, from where it was begun.
            flown.final_path = flown.final_path_from(db);
        } else {
            flown.settle(end.as_ref(), was_flying, nowhere, db);
        }
        (flown, lost)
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
        }
    }

    /// Goes on from what was kept. Tells whether a procedure is no longer in the present
    /// database: it is no longer in the plans either.
    pub(in crate::suite) fn remembering(
        fitted: Navigators,
        memory: PlanMemory,
        db: &dyn NavDb,
    ) -> (Self, bool) {
        let mut memory = memory.sound();
        let kept = |source, plan| {
            let unit = Navigation::of(source, fitted);
            Navigation::remembering(unit, plan, db)
        };
        let (own, own_lost) = kept(PlanSource::Internal, memory.own);
        let (flown, lost) = kept(PlanSource::Navigator, memory.navigator);
        let mut lost = own_lost || lost;
        for plan in &mut memory.stored {
            lost |= plan.look_up_again(db);
        }
        let fms = Self {
            own,
            navigator: NavigatorUnit::with(flown),
            steering: Steering::first(memory.source, fitted),
            crossfill: memory.crossfill,
            stored: memory.stored,
            user_points: memory.user_points,
            recent: memory.recent,
            scale: memory.scale,
            transition: memory.transition,
            ..Self::fitted(fitted)
        };
        (fms, lost)
    }
}
