//! Commands to the logs.

use crate::refusal::Refusal;
use crate::suite::Suite;
use crate::suite::logs::LogCommand;
use crate::suite::logs::track::TrackCommand;

impl Suite {
    pub(in crate::suite) fn command_log(&mut self, log: LogCommand) -> Result<(), Refusal> {
        // A saved track goes out by the card, which the flight plans have.
        if let LogCommand::Track(TrackCommand::Export(index)) = log {
            let track = self.logs.track.saved.get(index);
            let title = &track.ok_or(Refusal::NoSuchItem)?.name;
            return self.fms.card.export_track(index, title);
        }
        self.logs.command(log, self.sensed.utc_s)
    }
}
