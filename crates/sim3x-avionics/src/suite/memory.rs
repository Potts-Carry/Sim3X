//! What the unit remembers while it has no power.

#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};

use super::Suite;
use super::engine::EngineLog;
use super::fms::{Fms, PlanMemory};
use super::load::Load;
use super::logs::Logs;
use super::proximity::Proximity;
use super::radios::Radios;
use super::settings::{DisplaySetup, GMeterView, Settings};
use super::tanks::TankTimer;
use crate::aircraft::Aircraft;
use crate::navdata::NavDb;

/// What survives without power: the host keeps it, in whatever form it likes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Memory {
    /// What the pilot has set up.
    pub settings: Settings,
    /// The flight plans and the waypoints.
    pub plans: PlanMemory,
    /// The radios.
    pub radios: Radios,
    /// The load.
    pub load: Load,
    /// The fuel and the meters.
    pub engine: EngineLog,
    /// What the reminder to change tanks has counted.
    pub tanks: TankTimer,
    /// The flights and the tracks.
    pub logs: Logs,
    /// The waypoints with circles round them.
    pub proximity: Proximity,
    /// Messages about vertical navigation are given.
    pub vertical_messages: bool,
}

impl Suite {
    /// What is to be kept should the power go now.
    #[must_use]
    pub fn memory(&self) -> Memory {
        let on_ground = !self.timers.flying;
        let landed = self.sensed.gps.filter(|_| on_ground).map(|fix| fix.at);
        Memory {
            settings: self.settings.clone(),
            plans: self.fms.memory(landed),
            radios: self.radios.clone(),
            load: self.load.clone(),
            engine: self.engine.log(),
            tanks: self.tanks,
            logs: self.logs.clone(),
            proximity: self.proximity.clone(),
            vertical_messages: self.vnav.messages,
        }
    }

    /// The avionics of `aircraft` as power is applied again, with what was kept.
    ///
    /// The flight plans are as they were. Their procedures are of the database they were last
    /// flown with: [`look_up_plans`](Self::look_up_plans) has to follow, once it is known which
    /// database is in force.
    #[must_use]
    pub fn remembering(aircraft: Aircraft, memory: Memory) -> Self {
        let mut suite = Self::new(aircraft);
        suite.fms = Fms::remembering(suite.aircraft.navigators, memory.plans);
        suite.settings = started(memory.settings);
        suite.radios = Radios {
            transponder: memory
                .radios
                .transponder
                .restarted(suite.radios.transponder.mode),
            wireless: memory.radios.wireless.restarted(),
            ..memory.radios
        };
        if memory.load.stations_lb.len() == suite.load.stations_lb.len() {
            suite.load = memory.load;
        }
        if memory.engine.is_sound() {
            suite.engine.restore(&memory.engine);
        }
        // The fuel for the reminder is counted as the fuel used is: neither begins anew
        // with the power.
        suite.tanks = memory.tanks.sound();
        suite.logs = memory.logs.sound();
        suite.proximity = memory.proximity.sound();
        suite.vnav.messages = memory.vertical_messages;
        suite
    }

    /// Takes the procedures of the flight plans as `db` has them, and tells the crew when one
    /// is no longer in it. With a database that is not in force on the day of the flight this
    /// would throw away what the crew has planned, and the memory would keep it so.
    pub fn look_up_plans(&mut self, db: &dyn NavDb) {
        if self.fms.look_up_again(db) {
            let told = "Procedures not in the database were taken out of flight plans";
            self.alerts.tell(told, self.sensed.uptime_s);
        }
    }
}

/// The settings a unit starts with: the light, the traffic alerts and the common altimeter
/// setting are as when it was new, whatever they were, and the accelerometer has given the
/// compass its place back.
fn started(kept: Settings) -> Settings {
    let mut settings = kept;
    settings.display.backlight = DisplaySetup::default().backlight;
    settings.hazards.traffic.alerts = true;
    settings.pfd.baro_sync = true;
    if settings.pfd.g_meter == GMeterView::On {
        settings.pfd.g_meter = GMeterView::Auto;
    }
    settings
}
