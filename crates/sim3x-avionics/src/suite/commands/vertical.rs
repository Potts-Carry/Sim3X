//! Commands to vertical navigation.

use crate::command::VnavCommand;
use crate::refusal::Refusal;
use crate::suite::Suite;
use crate::suite::messages::Notice;

use super::number;

impl Suite {
    /// Ends a descent to a waypoint that is no longer ahead, which has nothing to end at.
    pub(in crate::suite) fn check_descent(&mut self) {
        let flown = |ident: &str| {
            let leg_end = self.fms.leg.as_ref().map(|leg| &leg.to);
            let mut ahead = self.fms.ahead().iter().chain(leg_end);
            ahead.any(|leg| leg.ends_at().is_some_and(|end| end.ident == ident))
        };
        let profile = self.vnav.profile.as_ref();
        if profile.is_some_and(|profile| !flown(&profile.waypoint)) {
            self.vnav.set(None);
            let cancelled = Notice::VnavCancelled.text();
            self.alerts.tell(cancelled, self.sensed.uptime_s);
        }
    }

    pub(in crate::suite) fn command_vnav(&mut self, vnav: VnavCommand) -> Result<(), Refusal> {
        match vnav {
            VnavCommand::Set(Some(profile)) => {
                number(profile.rate_fpm + profile.altitude_ft + profile.before_nm)?;
                self.vnav.set(Some(profile));
            }
            VnavCommand::Set(None) => self.vnav.set(None),
            VnavCommand::Capture => {
                if !self.vnav.capture(self.flight.altitude_ft) {
                    return Err(Refusal::NoVerticalProfile);
                }
            }
            VnavCommand::Messages(on) => self.vnav.messages = on,
        }
        Ok(())
    }
}
