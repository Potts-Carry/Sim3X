//! Commands to the radios.

use crate::command::{RadioCommand, TunerId};
use crate::refusal::Refusal;
use crate::suite::Suite;
use crate::suite::nav::{NavSource, SourceKind};

impl Suite {
    fn retuned(&mut self, id: TunerId) {
        if let (TunerId::Nav(n), NavSource::Vloc(selected)) = (id, self.nav.source)
            && n == selected
            && self.nav.cdi.kind != SourceKind::Gps
        {
            let mut afcs = self.afcs.clone();
            afcs.station_tuned(&self.situation());
            self.afcs = afcs;
        }
    }

    pub(in crate::suite) fn command_radio(&mut self, radio: RadioCommand) -> Result<(), Refusal> {
        if radio.radio().is_some_and(|id| !self.aircraft.has_radio(id)) {
            return Err(Refusal::NoSuchRadio);
        }
        let tuned = match radio {
            RadioCommand::Swap(id) | RadioCommand::Active(id, _) => Some(id),
            _ => None,
        };
        self.radios.command(radio, &self.sensed)?;
        if let Some(id) = tuned {
            self.retuned(id);
        }
        Ok(())
    }
}
