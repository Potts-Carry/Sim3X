//! Doing what the pilots ask for.
//!
//! A command is done whole or refused whole: a refused one changes nothing but the message
//! that says why. What the command changed is worked into the guidance at once, so the next
//! command finds it, however soon it comes.

mod autopilot;
mod plan;
mod radios;
mod selections;
mod settings;
mod source;
mod vertical;

use crate::command::{AlertCommand, Command, Select, Setting};
use crate::navdata::NavDb;
use crate::refusal::Refusal;

use super::Suite;
use super::logs::LogCommand;
use super::logs::track::TrackCommand;
use super::messages::Notice;

/// `value`, if it is a number at all: a command may come over a network.
fn number(value: f64) -> Result<f64, Refusal> {
    value
        .is_finite()
        .then_some(value)
        .ok_or(Refusal::ValueOutOfRange)
}

impl Suite {
    /// Does `command`.
    ///
    /// # Errors
    ///
    /// Returns why it was refused. The crew is told too, and nothing else has changed.
    pub fn command(&mut self, command: Command, db: &dyn NavDb) -> Result<(), Refusal> {
        let steers = matches!(
            command,
            Command::Select(Select::Course(_) | Select::TurnCourse(_) | Select::CentreCourse)
                | Command::Nav(_)
                | Command::Plan(_)
                | Command::Navigator(_)
                | Command::Vnav(_)
        );
        let asked = command.clone();
        let done = self.act(command, db);
        match done {
            Ok(()) if steers => self.navigate(),
            Ok(()) => {}
            Err(refusal) => {
                let notice = Notice::of(refusal, &asked).map(Notice::text);
                if let Some(message) = notice.or(refusal.message()) {
                    self.alerts.tell(message, self.sensed.uptime_s);
                }
            }
        }
        self.nav.measure(&self.sensed, db);
        done
    }

    fn act(&mut self, command: Command, db: &dyn NavDb) -> Result<(), Refusal> {
        if !self.reaches(&command) {
            return Err(Refusal::UnitSilent);
        }
        match command {
            Command::Select(select) => return self.select(select),
            Command::Nav(nav) => return self.command_nav(nav, db),
            Command::Radio(radio) => return self.command_radio(radio),
            Command::Plan(plan) => return self.command_plan(plan, db),
            Command::Navigator(navigator) => return self.command_navigator(navigator, db),
            Command::Afcs(key) => return self.press(key),
            Command::EmergencyGlide(glide) => return self.command_glide(glide, db),
            Command::Check(check) => return self.check(check),
            Command::Load(load) => return self.load.command(load),
            Command::Databases(databases) => return self.updates.command(databases),
            Command::Log(LogCommand::Track(TrackCommand::Export(index))) => {
                let track = self.logs.track.saved.get(index);
                let title = &track.ok_or(Refusal::NoSuchItem)?.name;
                return self.fms.card.export_track(index, title);
            }
            Command::Log(log) => return self.logs.command(log, self.sensed.utc_s),
            Command::Proximity(proximity) => return self.proximity.command(proximity),
            Command::Gps(gps) => return self.receiver.command(gps),
            Command::Vnav(vnav) => return self.command_vnav(vnav),
            Command::Engine(engine) => return self.engine.command(engine, &self.aircraft),
            Command::Alert(AlertCommand::Acknowledge) => {
                self.alerts.acknowledge();
                self.afcs.acknowledge();
            }
            Command::Alert(AlertCommand::SeeMessages) => self.alerts.see_messages(),
            Command::Alert(AlertCommand::SilenceTerrain) => {
                self.hazards.silence_terrain();
            }
            Command::Alert(AlertCommand::SilenceTraffic) => {
                self.hazards.traffic_silenced = self.hazards.traffic_alert().is_some();
            }
            Command::Timer(timer) => self.timers.command(timer),
            Command::Set(Setting::Nearest(nearest)) => {
                number(nearest.criteria.runway_ft)?;
                self.settings.nearest = nearest;
            }
            Command::Set(setting) => self.set(setting),
            Command::MemoryFull(full) => self.status.memory_full = full,
            Command::RestartDisplay => self.restart_display(),
        }
        Ok(())
    }
}
