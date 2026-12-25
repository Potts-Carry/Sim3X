//! One navigator at work: its plan, the leg being flown and the guidance along it.

use alloc::string::String;

use serde::{Deserialize, Serialize};

use crate::aircraft::Navigators;
use crate::earth::LatLon;
use crate::navdata::{ApproachGuidance, FixRole, ProcedureKind};

use super::{
    ActiveLeg, FinalPath, FlightPlan, GlidepathSignal, GpsGuidance, LegKind, LoadedProcedure,
    PlanPoint, PlanSource, PointOrigin, Sequence, sequence::SequenceEvent,
};

/// A flight plan and how far it has been flown. The external navigator has one and the
/// display has one.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Navigation {
    /// Which of the two this is.
    pub source: PlanSource,
    /// It flies departures, arrivals and approaches.
    pub flies_procedures: bool,
    /// The active flight plan.
    pub plan: FlightPlan,
    /// The leg being flown.
    pub leg: Option<ActiveLeg>,
    /// Whether the plan goes on by itself at the end of that leg.
    pub sequence: Sequence,
    /// The final path of the loaded approach.
    pub final_path: Option<FinalPath>,
    /// Guidance along the leg, while there is a position.
    pub guidance: Option<GpsGuidance>,
    /// Vertical guidance of a satellite approach.
    pub glidepath: Option<GlidepathSignal>,
    /// The receiver has not the corrections the approach's glidepath needs, which leaves
    /// lateral guidance alone.
    pub downgraded: bool,
}

impl Navigation {
    /// That of `source` where these navigators are `fitted`, with no plan and nothing to fly
    /// to.
    pub(super) fn of(source: PlanSource, fitted: Navigators) -> Self {
        Self {
            source,
            flies_procedures: match source {
                PlanSource::Navigator => true,
                PlanSource::Internal => fitted.own_procedures,
            },
            ..Self::default()
        }
    }

    /// The same without a plan and with nothing to fly to.
    pub(super) fn emptied(&self) -> Self {
        Self {
            source: self.source,
            flies_procedures: self.flies_procedures,
            ..Self::default()
        }
    }

    /// The course held through the active point instead of flying on from it, degrees
    /// magnetic.
    #[must_use]
    pub const fn obs_deg(&self) -> Option<f64> {
        match self.sequence {
            Sequence::Held(course) => Some(course),
            Sequence::Running | Sequence::Suspended => None,
        }
    }

    /// The plan waits at the missed approach point.
    #[must_use]
    pub const fn is_suspended(&self) -> bool {
        matches!(self.sequence, Sequence::Suspended)
    }

    /// Makes `leg` the active one, from which the plan goes on by itself.
    pub(super) fn begin(&mut self, leg: ActiveLeg) {
        self.sequence = self.sequence.after(SequenceEvent::NewLeg);
        self.leg = Some(leg);
    }

    /// Index in the plan of the point the active leg ends at.
    #[must_use]
    pub fn active_index(&self) -> Option<usize> {
        match self.leg.as_ref()?.kind {
            LegKind::Plan(index) | LegKind::DirectToPlan(index) | LegKind::Vectors(index) => {
                Some(index)
            }
            LegKind::DirectTo => None,
        }
    }

    /// The final course is being flown to from vectors.
    #[must_use]
    pub fn on_vectors(&self) -> bool {
        let kind = self.leg.as_ref().map(|leg| leg.kind);
        matches!(kind, Some(LegKind::Vectors(_)))
    }

    /// The approach is being flown: the active leg ends at one of its points.
    #[must_use]
    pub fn approach_active(&self) -> bool {
        let leg = self.leg.as_ref();
        leg.is_some_and(|leg| leg.to.origin == PointOrigin::Procedure(ProcedureKind::Approach))
    }

    /// The approach in the plan.
    #[must_use]
    pub fn approach(&self) -> Option<&LoadedProcedure> {
        self.plan.procedure(ProcedureKind::Approach)
    }

    /// The guidance the approach gives now, once its final segment is being flown to.
    #[must_use]
    pub fn approach_guidance(&self) -> Option<ApproachGuidance> {
        if !self.flies_procedures {
            return None;
        }
        let role = self.leg.as_ref()?.to.role;
        matches!(role, FixRole::Final | FixRole::MissedApproachPoint)
            .then(|| self.approach().map(|loaded| loaded.guidance))
            .flatten()
    }

    /// The points still to be flown, from the one the active leg ends at.
    #[must_use]
    pub fn ahead(&self) -> &[PlanPoint] {
        self.active_index()
            .and_then(|index| self.plan.points.get(index..))
            .unwrap_or_default()
    }

    /// Place in [`Self::ahead`] of the point the flight ends at: the missed approach point
    /// while an approach leads to it, else the last.
    #[must_use]
    pub fn landing(&self) -> Option<usize> {
        let ahead = self.ahead();
        let missed = |p: &PlanPoint| p.role == FixRole::MissedApproachPoint;
        ahead
            .iter()
            .position(missed)
            .or_else(|| ahead.len().checked_sub(1))
    }

    /// Makes the plan's leg ending at `index` active.
    pub(super) fn fly_leg(&mut self, index: usize, here: Option<LatLon>) {
        let Some(to) = self.plan.points.get(index).cloned() else {
            self.leg = None;
            return;
        };
        let before = index
            .checked_sub(1)
            .and_then(|before| self.plan.points.get(before));
        let from = before.map(|p| (p.point.at, p.point.ident.clone()));
        let start = from.or_else(|| here.map(|at| (at, String::new())));
        let (from, from_ident) = start.unwrap_or((to.point.at, String::new()));
        self.begin(ActiveLeg {
            kind: LegKind::Plan(index),
            from,
            from_ident,
            to,
        });
    }

    /// Flies direct to `to` from `here`; a point of the plan is rejoined there.
    pub(super) fn fly_direct(&mut self, to: PlanPoint, plan_index: Option<usize>, here: LatLon) {
        self.begin(ActiveLeg {
            kind: plan_index.map_or(LegKind::DirectTo, LegKind::DirectToPlan),
            from: here,
            from_ident: String::new(),
            to,
        });
    }
}
