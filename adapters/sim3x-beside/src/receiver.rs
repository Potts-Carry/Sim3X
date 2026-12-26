//! The receiver of the data link: the airports' reports, the winds and temperatures aloft and the
//! tops of the clouds that simulated ground stations send, made of the air that the simulator
//! tells of.
//!
//! The stations are made up, as in [`sim3x_stations`], and are heard beside every simulator; the
//! weather is the simulator's own. While that tells nothing of its air the stations send none,
//! and the panel says that it has no weather.

mod round;
#[cfg(test)]
mod tests;

use round::{Question, Round};
use sim3x_avionics::earth::{FEET_PER_METRE, LatLon};
use sim3x_avionics::navdata::NavDb;
use sim3x_avionics::sensed::{Sensed, Weather, WeatherProduct};
use sim3x_stations::{Ground, Reading};

/// What is received, one after the other when several are due.
const PRODUCTS: [WeatherProduct; 3] = [
    WeatherProduct::Metar,
    WeatherProduct::Aloft,
    WeatherProduct::CloudTops,
];
/// Height of the mast with the instruments of a weather station, feet.
const MAST_FT: f64 = 10.0 * FEET_PER_METRE;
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
    /// The airport, or a place in the air.
    pub at: LatLon,
    /// The height of the ground there, or of the place in the air, feet above the sea.
    pub elevation_ft: f64,
    /// How far above that the air is wanted, feet.
    pub mast_ft: f64,
}

impl Place {
    /// At the mast of a weather station on ground of this height, feet.
    #[must_use]
    pub const fn on_mast(at: LatLon, elevation_ft: f64) -> Self {
        Self {
            at,
            elevation_ft,
            mast_ft: MAST_FT,
        }
    }

    /// At an altitude, feet.
    #[must_use]
    pub const fn in_free_air(at: LatLon, altitude_ft: f64) -> Self {
        Self {
            at,
            elevation_ft: altitude_ft,
            mast_ft: 0.0,
        }
    }

    /// The height above the sea at which the air is wanted, metres.
    #[must_use]
    pub fn altitude_m(&self) -> f64 {
        (self.elevation_ft + self.mast_ft) / FEET_PER_METRE
    }
}

/// What a simulator tells of its air.
#[derive(Debug, Clone, PartialEq)]
pub struct Answer {
    /// Where it was asked for.
    pub place: Place,
    /// What a weather station reads there. None where the simulator does not know.
    pub reading: Option<Reading>,
    /// The top of the highest cloud over the place, feet above the sea. None without a cloud.
    pub cloud_top_ft: Option<f64>,
}

/// A place whose air was asked for.
#[derive(Debug, Clone, PartialEq)]
struct Asked {
    question: Question,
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
    /// When each product was last sent.
    sent_utc_s: Vec<(WeatherProduct, f64)>,
    /// The simulator is left alone until then, seconds.
    quiet_until_s: f64,
    /// It tells of its air.
    is_told: bool,
    incoming: Option<Incoming>,
}

/// The product that is being received.
#[derive(Debug, Clone, PartialEq)]
struct Incoming {
    round: Round,
    asked: Option<Asked>,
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
        // Where no station is known to stand, one is taken to be in reach once weather comes.
        let is_heard = !is_deaf && stations.as_ref().is_none_or(|heard| !heard.is_empty());
        if is_heard {
            self.go_on(here.0, utc_s, db);
        } else {
            self.lose();
        }
        if is_heard && (self.is_told || stations.is_some()) {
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
        Some(asked.question.place)
    }

    /// Takes what the simulator told. What was not asked for, or too long ago, is of no use.
    pub(crate) fn hear(&mut self, answer: Answer) {
        let Some((incoming, utc_s)) = self.incoming.as_mut().zip(self.now_utc_s) else {
            return;
        };
        let place = answer.place;
        let asked = incoming
            .asked
            .take_if(|asked| asked.question.place == place);
        if let Some(asked) = asked {
            self.is_told |= incoming.round.take(asked.question, answer, utc_s);
        }
    }

    fn grow_older(&mut self, utc_s: f64) {
        let since_s = self.now_utc_s.map_or(0.0, |then| utc_s - then);
        if since_s < 0.0 {
            // What was observed later than now is not known now.
            self.held = None;
            self.incoming = None;
            self.sent_utc_s.clear();
        }
        self.now_utc_s = Some(utc_s);
        if let Some(held) = &mut self.held {
            held.grow_older(since_s.max(0.0) / 60.0);
        }
    }

    /// What was coming in is lost, and has to be sent again.
    fn lose(&mut self) {
        if let Some(incoming) = self.incoming.take() {
            self.forget(incoming.round.product);
        }
    }

    fn forget(&mut self, product: WeatherProduct) {
        self.sent_utc_s.retain(|(sent, _)| *sent != product);
    }

    /// Asks for the next place when it is time to.
    fn go_on(&mut self, at: LatLon, utc_s: f64, db: &dyn NavDb) {
        let due = self.due(utc_s);
        let Some(incoming) = &mut self.incoming else {
            if let Some(product) = due {
                self.forget(product);
                self.sent_utc_s.push((product, utc_s));
                self.incoming = Some(Incoming {
                    round: Round::begin(product, at, db),
                    asked: None,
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
        let since_s = self.on_s;
        incoming.asked = incoming.round.ask().map(|question| Asked {
            question,
            since_s,
            before: 0,
            is_new: true,
        });
        if incoming.asked.is_none() {
            self.keep();
        }
    }

    /// The first product that is to be sent again.
    fn due(&self, utc_s: f64) -> Option<WeatherProduct> {
        if self.on_s < self.quiet_until_s {
            return None;
        }
        let is_due = |product: &WeatherProduct| {
            let mut sent = self.sent_utc_s.iter().filter(|(sent, _)| sent == product);
            let every_s = product.sent_every_min() * 60.0;
            sent.all(|(_, sent_utc_s)| utc_s - sent_utc_s >= every_s)
        };
        PRODUCTS.into_iter().find(is_due)
    }

    /// Puts what was received in the place of what is held of it.
    fn keep(&mut self) {
        let incoming = self.incoming.take();
        let is_known = incoming.and_then(|incoming| incoming.round.keep(&mut self.held));
        self.is_told = is_known.unwrap_or(self.is_told);
    }
}
