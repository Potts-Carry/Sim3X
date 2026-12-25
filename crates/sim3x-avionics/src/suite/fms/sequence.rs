//! Whether a plan goes on by itself from one leg to the next.

use serde::{Deserialize, Serialize};

/// What becomes of the plan at the end of the active leg.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub enum Sequence {
    /// The next leg follows.
    #[default]
    Running,
    /// The pilot holds this course through the active point, degrees magnetic, and the plan
    /// waits for its release.
    Held(f64),
    /// The missed approach point is reached, and the plan waits for the pilot to fly on.
    Suspended,
}

/// Something that starts or stops the sequence.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum SequenceEvent {
    /// The pilot chooses a course through the active point, degrees magnetic.
    Hold(f64),
    /// The pilot lets that course go.
    Release,
    /// The aircraft is at the missed approach point.
    ReachedMissedApproach,
    /// Another leg is flown, by the pilot's choice or because its turn has come.
    NewLeg,
}

impl Sequence {
    /// What it is after `event`.
    pub(super) const fn after(self, event: SequenceEvent) -> Self {
        match (self, event) {
            // A course is held from wherever the plan is, and turned while it is held.
            (_, SequenceEvent::Hold(course)) => Self::Held(course),
            (_, SequenceEvent::NewLeg) | (Self::Held(_), SequenceEvent::Release) => Self::Running,
            (Self::Running, SequenceEvent::ReachedMissedApproach) => Self::Suspended,
            // What is not held cannot be let go, and what waits already goes on waiting.
            (Self::Running | Self::Suspended, SequenceEvent::Release)
            | (Self::Held(_) | Self::Suspended, SequenceEvent::ReachedMissedApproach) => self,
        }
    }
}
