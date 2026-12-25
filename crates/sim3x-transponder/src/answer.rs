//! What the unit sends on the air.

use sim3x_lines::{Code, FlightId, Height, Latitude, Longitude, PressureAltitude, TransponderMode};

use crate::{Place, Transponder};

/// What the unit does now, by its mode and by whether the aircraft flies. The crew cannot
/// choose the ground (XMD-015).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Operation {
    /// It is silent.
    Standby,
    /// It replies without altitude.
    On,
    /// It replies to surface radar.
    Ground,
    /// It replies with altitude.
    Altitude,
}

/// A kind of interrogation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Interrogation {
    /// For the code, Mode A.
    Code,
    /// For the altitude, Mode C.
    Altitude,
    /// To every aircraft that has not been found yet.
    AllCall,
    /// To this aircraft alone, Mode S.
    Selective,
}

/// What goes into an answer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Answer {
    /// The code.
    pub code: Code,
    /// The pressure altitude, where it is reported and known.
    pub altitude: Option<PressureAltitude>,
    /// The identification pulse goes with it.
    pub ident: bool,
}

/// What the unit broadcasts to everyone.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Broadcast {
    /// The flight identification.
    pub flight_id: FlightId,
    /// The latitude.
    pub latitude: Latitude,
    /// The longitude.
    pub longitude: Longitude,
    /// The altitude, if the one that belongs to the mode is known.
    pub altitude: Option<BroadcastAltitude>,
    /// The aircraft is known to be on the ground.
    pub on_ground: bool,
    /// The identification pulse is being sent.
    pub ident: bool,
}

/// The altitude in a broadcast.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BroadcastAltitude {
    /// At 1013.25 hPa.
    Pressure(PressureAltitude),
    /// By satellite.
    Satellite(Height),
}

impl Transponder {
    /// What it does now, and nothing while it is off.
    pub fn operation(&self) -> Option<Operation> {
        self.is_on().then(|| match self.kept.mode {
            TransponderMode::Standby => Operation::Standby,
            TransponderMode::On => Operation::On,
            TransponderMode::Altitude if self.is_on_ground() => Operation::Ground,
            TransponderMode::Altitude => Operation::Altitude,
        })
    }

    /// Whether the aircraft is known to be on the ground. If the unit cannot tell, it counts
    /// itself as in the air (XMD-022).
    fn is_on_ground(&self) -> bool {
        self.heard.place == Some(Place::Ground)
    }

    /// What it does while it sends at all.
    fn sending(&self) -> Option<Operation> {
        self.operation()
            .filter(|operation| *operation != Operation::Standby)
    }

    /// Its answer to an interrogation, if it gives one.
    ///
    /// The code stands in each answer, and the altitude in all but the one for the code. What a
    /// format of the air carries of that is for whoever sends it.
    pub fn answer(&self, to: Interrogation) -> Option<Answer> {
        let operation = self.sending()?;
        let is_answered = match to {
            // XMD-013: on the ground this is said of replies with altitude alone.
            Interrogation::Code | Interrogation::Altitude => operation != Operation::Ground,
            // XMD-023: in every mode.
            Interrogation::AllCall => !self.is_on_ground(),
            Interrogation::Selective => true,
        };
        let reports = operation != Operation::On && to != Interrogation::Code;
        is_answered.then(|| Answer {
            code: self.kept.code,
            altitude: self.heard.altitude.filter(|_| reports),
            ident: self.is_identifying(),
        })
    }

    /// Whether it sends by itself what lets others find it (XMD-014).
    pub fn squitters(&self) -> bool {
        self.sending().is_some()
    }

    /// Its broadcast: nothing in standby, without a position, and while the crew does not let
    /// it.
    pub fn broadcast(&self) -> Option<Broadcast> {
        let operation = self.sending()?;
        let position = self.heard.position.filter(|_| self.kept.broadcasts)?;
        let altitude = if operation == Operation::On {
            position.height.map(BroadcastAltitude::Satellite)
        } else {
            self.heard.altitude.map(BroadcastAltitude::Pressure)
        };
        Some(Broadcast {
            flight_id: self.kept.flight_id,
            latitude: position.latitude,
            longitude: position.longitude,
            altitude,
            on_ground: self.is_on_ground(),
            ident: self.is_identifying(),
        })
    }
}
