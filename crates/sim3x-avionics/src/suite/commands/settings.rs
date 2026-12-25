//! What the pilots set up.

use crate::command::Setting;
use crate::refusal::Refusal;
use crate::suite::Suite;

use super::number;

impl Suite {
    pub(in crate::suite) fn set(&mut self, setting: Setting) -> Result<(), Refusal> {
        let settings = &mut self.settings;
        match setting {
            Setting::Units(units) => settings.units = units,
            Setting::Pfd(pfd) => settings.pfd = pfd,
            Setting::Display(display) => settings.display = display,
            Setting::Sound(sound) => settings.sound = sound,
            Setting::Time(time) => settings.time = time,
            Setting::Position(position) => settings.position = position,
            Setting::Alarms(alarms) => settings.alarms = alarms,
            Setting::Engine(engine) => settings.engine = engine,
            Setting::DataBar(bar) => settings.data_bar = bar,
            Setting::Map(map) => settings.map = map,
            Setting::Hazards(hazards) => settings.hazards = hazards,
            Setting::Info(fields) => settings.info_fields = fields,
            Setting::Track(track) => settings.track = track,
            Setting::Nearest(nearest) => {
                number(nearest.criteria.runway_ft)?;
                settings.nearest = nearest;
            }
        }
        Ok(())
    }
}
