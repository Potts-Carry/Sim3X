//! Which navigator steers, and why.
//!
//! The pilot chooses one. The display takes over by itself when the external navigator can
//! no longer be followed, and gives the lead back once that works again, unless the pilot
//! has by then gone another way with the display's own plan.

use serde::{Deserialize, Serialize};

use crate::aircraft::Navigators;
use crate::refusal::PlanRefusal;

use super::PlanSource;

/// The navigator has worked this long without a break before it is trusted again, seconds.
const TRUSTED_AFTER_S: f64 = 5.0;

/// Which navigator steers, and who decided it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Steering {
    /// The external navigator, as the pilot chose.
    #[default]
    External,
    /// The display's own receiver, as the pilot chose.
    Internal,
    /// The display's own receiver, because the navigator the pilot chose has failed.
    Reverted,
}

/// Whether the external navigator can be followed.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub enum Health {
    /// It can.
    #[default]
    Working,
    /// It cannot.
    Lost,
    /// It can again since this moment of the display's clock, seconds, which may not last.
    Returning(f64),
}

impl Health {
    /// What it is at `now_s`, when the navigator can be followed or cannot.
    pub(super) fn next(self, followed: bool, now_s: f64) -> Self {
        match (self, followed) {
            (_, false) => Self::Lost,
            (Self::Working, true) => Self::Working,
            (Self::Lost, true) => Self::Returning(now_s),
            (Self::Returning(since), true) if now_s < since => Self::Returning(now_s),
            (Self::Returning(since), true) if now_s - since >= TRUSTED_AFTER_S => Self::Working,
            (Self::Returning(since), true) => Self::Returning(since),
        }
    }
}

impl Steering {
    /// The one that steers.
    #[must_use]
    pub const fn source(self) -> PlanSource {
        match self {
            Self::External => PlanSource::Navigator,
            Self::Internal | Self::Reverted => PlanSource::Internal,
        }
    }

    /// Which of these navigators steers when the power comes on and the pilot has last
    /// `chosen` one.
    pub(super) const fn first(chosen: PlanSource, fitted: Navigators) -> Self {
        match chosen {
            PlanSource::Navigator if fitted.external => Self::External,
            PlanSource::Navigator | PlanSource::Internal => Self::Internal,
        }
    }

    /// After the pilot has chosen `source`. A navigator that has failed cannot be chosen, nor
    /// one that is not `fitted`.
    pub(super) const fn choose(
        self,
        source: PlanSource,
        health: Health,
        fitted: Navigators,
    ) -> Result<Self, PlanRefusal> {
        match (source, health) {
            (PlanSource::Internal, _) => Ok(Self::Internal),
            (PlanSource::Navigator, _) if !fitted.external => Err(PlanRefusal::NavigatorLost),
            (PlanSource::Navigator, Health::Lost) => Err(PlanRefusal::NavigatorLost),
            (PlanSource::Navigator, _) => Ok(Self::External),
        }
    }

    /// After the navigator has failed or come back. The pilot `went_on` when the display's
    /// own plan now leads another way than the navigator's.
    pub(super) const fn follow(self, health: Health, went_on: bool) -> Self {
        match (self, health) {
            (Self::External, Health::Lost) => Self::Reverted,
            (Self::Reverted, Health::Working) if went_on => Self::Internal,
            (Self::Reverted, Health::Working) => Self::External,
            _ => self,
        }
    }
}
