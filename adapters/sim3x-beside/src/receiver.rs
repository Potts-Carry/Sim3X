//! The receiver of the data link: the airports' reports that simulated ground stations send,
//! made of the air that the simulator tells of.
//!
//! The stations are made up, as in [`sim3x_stations`]; the weather is the simulator's own. While
//! that tells nothing of its air there are neither, and the panel says that it has no weather.

#[cfg(test)]
mod tests;

use sim3x_avionics::earth::LatLon;
use sim3x_avionics::navdata::{NavDb, NavPoint};
use sim3x_avionics::sensed::{Metar, Sensed, Weather, WeatherProduct};
use sim3x_stations::{Ground, Reading, reporting};

/// An answer that takes longer than this does not come any more, seconds.
const PATIENCE_S: f64 = 2.0;
/// The same place is asked for so many times.
const TRIES: u8 = 2;
/// A simulator that did not answer is asked again after this long, seconds: its plugin may have
/// been started since.
const AGAIN_S: f64 = 10.0;

/// Where a simulator is asked for its air.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Place {
    /// The airport.
    pub at: LatLon,
    /// The height of the ground there, feet above the sea.
    pub elevation_ft: f64,
}

/// What a simulator tells of its air.
#[derive(Debug, Clone, PartialEq)]
pub struct Answer {
    /// Where it was asked for.
    pub place: Place,
    /// What a weather station reads there. None where the simulator does not know.
    pub reading: Option<Reading>,
}

/// An airport whose air was asked for.
#[derive(Debug, Clone, PartialEq)]
struct Asked {
    station: NavPoint,
    place: Place,
    since_s: f64,
    /// How many times it was, before this one.
    before: u8,
    /// The simulator is still to be told.
    is_new: bool,
}

/// The receiver.
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Receiver {
    ground: Ground,
    held: Option<Weather>,
    now_utc_s: Option<f64>,
    /// How long the receiver has been on, seconds.
    on_s: f64,
    /// When the reports were last sent.
    sent_utc_s: Option<f64>,
    /// The simulator is left alone until then, seconds.
    quiet_until_s: f64,
    /// It tells of its air.
    is_told: bool,
    incoming: Option<Incoming>,
}

/// The reports partly received.
#[derive(Debug, Clone, PartialEq, Default)]
struct Incoming {
    /// The airports that are still to be asked for, the nearest last.
    waiting: Vec<NavPoint>,
    asked: Option<Asked>,
    of: Vec<Metar>,
}

impl Receiver {
    /// Goes on for `dt_s` and adds to `sensed` what it holds and which stations it hears. It
    /// needs the position and the time that are in there. One that `is_deaf` hears nobody, and
    /// what it holds grows old.
    pub(crate) fn receive(
        &mut self,
        sensed: &mut Sensed,
        is_deaf: bool,
        dt_s: f64,
        db: &dyn NavDb,
    ) {
        self.on_s += dt_s;
        // The altimeter says how far it is to the horizon when the satellites do not.
        let pressure_ft = sensed.air.as_ref().map(|air| air.pressure_alt_ft);
        let here = sensed.gps.as_ref().map(|fix| {
            let altitude_ft = fix.altitude_ft.or(pressure_ft);
            (fix.at, altitude_ft.unwrap_or_default())
        });
        let Some((here, utc_s)) = here.zip(sensed.utc_s) else {
            self.lose();
            sensed.weather.clone_from(&self.held);
            return;
        };
        self.grow_older(utc_s);
        self.ground.look(here.0, self.on_s, db);
        let stations = self.ground.heard(here);
        // Where no station is known to stand, one is taken to be in reach.
        let is_heard = !is_deaf && stations.as_ref().is_none_or(|heard| !heard.is_empty());
        if is_heard {
            self.go_on(here.0, utc_s, db);
        } else {
            self.lose();
        }
        if self.is_told && is_heard {
            sensed.data_link.uplink = true;
            sensed.data_link.stations = stations.unwrap_or_default();
        }
        sensed.weather.clone_from(&self.held);
    }

    /// Where the simulator is to be asked for its air now, once for every time.
    pub(crate) fn asks(&mut self) -> Option<Place> {
        let asked = self.incoming.as_mut()?.asked.as_mut();
        let asked = asked.filter(|asked| asked.is_new)?;
        asked.is_new = false;
        Some(asked.place)
    }

    /// Takes what the simulator told. What was not asked for, or too long ago, is of no use.
    pub(crate) fn hear(&mut self, answer: Answer) {
        let Some(incoming) = &mut self.incoming else {
            return;
        };
        let place = answer.place;
        let Some(asked) = incoming.asked.take_if(|asked| asked.place == place) else {
            return;
        };
        if let Some((reading, utc_s)) = answer.reading.zip(self.now_utc_s) {
            incoming.of.push(reading.report(&asked.station, utc_s));
            self.is_told = true;
        }
    }

    fn grow_older(&mut self, utc_s: f64) {
        let since_s = self.now_utc_s.map_or(0.0, |then| utc_s - then);
        if since_s < 0.0 {
            // What was observed later than now is not known now.
            self.held = None;
            self.incoming = None;
            self.sent_utc_s = None;
        }
        self.now_utc_s = Some(utc_s);
        if let Some(held) = &mut self.held {
            held.grow_older(since_s.max(0.0) / 60.0);
        }
    }

    /// What was coming in is lost, and has to be sent again.
    fn lose(&mut self) {
        if self.incoming.take().is_some() {
            self.sent_utc_s = None;
        }
    }

    /// Asks for the next report when it is time to.
    fn go_on(&mut self, at: LatLon, utc_s: f64, db: &dyn NavDb) {
        let is_due = self.is_due(utc_s);
        let Some(incoming) = &mut self.incoming else {
            if is_due {
                self.sent_utc_s = Some(utc_s);
                let mut waiting = reporting(at, db);
                waiting.reverse();
                self.incoming = Some(Incoming {
                    waiting,
                    ..Incoming::default()
                });
            }
            return;
        };
        if let Some(asked) = &mut incoming.asked {
            if self.on_s - asked.since_s < PATIENCE_S {
                return;
            }
            asked.before = asked.before.saturating_add(1);
            asked.since_s = self.on_s;
            asked.is_new = true;
            if asked.before >= TRIES {
                // Nobody answers, and nobody will tell the rest.
                self.lose();
                self.is_told = false;
                self.quiet_until_s = self.on_s + AGAIN_S;
            }
            return;
        }
        incoming.ask_next(self.on_s);
        if incoming.asked.is_none() {
            self.keep();
        }
    }

    fn is_due(&self, utc_s: f64) -> bool {
        let every_s = WeatherProduct::Metar.sent_every_min() * 60.0;
        let is_over = |sent_utc_s| utc_s - sent_utc_s >= every_s;
        self.on_s >= self.quiet_until_s && self.sent_utc_s.is_none_or(is_over)
    }

    /// Puts the reports in the place of those before them. Without any, the simulator knows
    /// nothing of its air here, and what was held only grows old.
    fn keep(&mut self) {
        let metars = self.incoming.take().unwrap_or_default().of;
        self.is_told = !metars.is_empty();
        if self.is_told {
            self.held.get_or_insert_default().metars = metars;
        }
    }
}

impl Incoming {
    /// Asks at `on_s` for the air at the next airport whose height is known.
    fn ask_next(&mut self, on_s: f64) {
        while let Some(station) = self.waiting.pop() {
            let Some(elevation_ft) = station.elevation_ft else {
                continue;
            };
            let place = Place {
                at: station.at,
                elevation_ft,
            };
            self.asked = Some(Asked {
                station,
                place,
                since_s: on_s,
                before: 0,
                is_new: true,
            });
            return;
        }
    }
}
