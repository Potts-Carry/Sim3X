//! Flying direct to a point, and going back to the plan.

use alloc::string::String;

use crate::earth::{LatLon, wrap_360};
use crate::navdata::NavPoint;
use crate::refusal::Refusal;

use super::command::Here;
use super::sequence::SequenceEvent;
use super::{LegKind, Navigation, PlanPoint, Sequence};

impl Navigation {
    pub(super) fn direct_to(
        &mut self,
        point: NavPoint,
        course: Option<f64>,
        here: Here,
    ) -> Result<(), Refusal> {
        let at = here.at.ok_or(Refusal::NoPosition)?;
        let in_plan = self
            .plan
            .points
            .iter()
            .position(|p| p.point.ident == point.ident && p.point.kind == point.kind);
        let to = in_plan
            .and_then(|index| self.plan.points.get(index).cloned())
            .unwrap_or_else(|| PlanPoint::new(point));
        // A course chosen by the pilot starts far enough back to be intercepted.
        let from = course.map_or(at, |magnetic| start_of(to.point.at, magnetic, here));
        self.fly_direct(to, in_plan, from);
        Ok(())
    }

    pub(super) fn cancel_direct(&mut self, here: Here) {
        let resume = match self.leg.as_ref().map(|leg| leg.kind) {
            Some(LegKind::DirectToPlan(index) | LegKind::Vectors(index)) => Some(index),
            Some(LegKind::DirectTo | LegKind::Plan(_)) => self.nearest_leg(here.at, 0),
            None => return,
        };
        match resume {
            Some(index) => self.fly_leg(index, here.at),
            None => self.leg = None,
        }
    }

    /// Goes on after a time in which nothing followed the aircraft: along the leg of the
    /// plan it is closest to, but along none that lay behind already.
    pub(super) fn resume(&mut self, here: Option<LatLon>) {
        self.sequence = Sequence::Running;
        if let Some(LegKind::Plan(index)) = self.leg.as_ref().map(|leg| leg.kind)
            && let Some(nearest) = self.nearest_leg(here, index.saturating_sub(1))
            && nearest != index
        {
            self.fly_leg(nearest, here);
        }
    }

    /// The leg of the plan the aircraft is closest to, of those from the point at `first`
    /// on.
    fn nearest_leg(&self, here: Option<LatLon>, first: usize) -> Option<usize> {
        let here = here?;
        let ends = self.plan.points.iter().zip(self.plan.points.iter().skip(1));
        ends.enumerate()
            .skip(first)
            .map(|(index, (a, b))| {
                let (from, to) = (a.point.at, b.point.at);
                let place = here.about(from, from.course_deg(to));
                let length = from.distance_nm(to);
                let beyond = (place.along_nm - length).max(-place.along_nm).max(0.0);
                (index + 1, place.across_nm.abs() + beyond)
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(index, _)| index)
    }

    /// Holds the magnetic `course` through the active point.
    pub(super) fn hold_course(&mut self, course: f64) -> Result<(), Refusal> {
        self.leg.as_ref().ok_or(Refusal::NoReference)?;
        let hold = SequenceEvent::Hold(wrap_360(course));
        self.sequence = self.sequence.after(hold);
        Ok(())
    }

    /// Flies on from the missed approach point the plan waits at.
    pub(super) fn fly_on(&mut self, here: Here) -> Result<(), Refusal> {
        if !self.is_suspended() {
            return Ok(());
        }
        let next = self.active_index().map(|index| index + 1);
        let next = next.filter(|next| *next < self.plan.points.len());
        self.fly_leg(next.ok_or(Refusal::NoMissedApproach)?, here.at);
        Ok(())
    }

    /// Lets the plan go on. The leg goes on along the course that was held, and the plan
    /// with the next one where the point already lies behind.
    pub(super) fn release_course(&mut self, here: Here) {
        let Some(held) = self.obs_deg() else {
            return;
        };
        self.sequence = self.sequence.after(SequenceEvent::Release);
        let past = self.guidance.is_some_and(|guidance| !guidance.to);
        let next = self.active_index().map(|index| index + 1);
        match next.filter(|next| past && *next < self.plan.points.len()) {
            Some(next) => self.fly_leg(next, here.at),
            None => {
                if let Some(leg) = &mut self.leg {
                    leg.from = start_of(leg.to.point.at, held, here);
                    leg.from_ident = String::new();
                }
            }
        }
    }
}

/// Where a leg to `to` along the magnetic `course` starts: far enough back to be
/// intercepted from `here`.
fn start_of(to: LatLon, course: f64, here: Here) -> LatLon {
    let back = wrap_360(course + here.variation_deg + 180.0);
    let out = here.at.map_or(0.0, |at| at.distance_nm(to));
    to.moved(back, out.max(5.0) + 5.0)
}
