//! The crew's answers to the alerts.

use crate::command::AlertCommand;
use crate::suite::Suite;

impl Suite {
    pub(in crate::suite) fn command_alert(&mut self, alert: AlertCommand) {
        match alert {
            AlertCommand::Acknowledge => {
                self.alerts.acknowledge();
                self.afcs.acknowledge();
            }
            AlertCommand::SeeMessages => self.alerts.see_messages(),
            AlertCommand::SilenceTerrain => {
                self.hazards.silence_terrain();
            }
            AlertCommand::SilenceTraffic => {
                self.hazards.traffic_silenced = self.hazards.traffic_alert().is_some();
            }
        }
    }
}
