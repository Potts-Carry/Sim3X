//! What the installer has set, and the limits of the unit.

use sim3x_lines::Code;

use crate::FlightLimits;

/// The installer's settings. They are part of the unit and outlast its supply (XMM-004).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Setup {
    /// The start contact is wired to ground: the unit comes on with its supply, without a key
    /// (XPW-016). Otherwise it stays off until a key is pressed (XPW-017).
    pub starts_with_supply: bool,
    /// On leaving the ground, standby gives way to replies with altitude (XMD-018, XMD-019).
    pub leaves_standby_in_flight: bool,
    /// The code for flight under visual rules (XCD-014).
    pub visual_code: Code,
    /// From when on the aircraft counts as flying, which depends on its kind (XMD-020).
    pub flight: FlightLimits,
    /// The limits of the unit.
    pub limits: Limits,
}

/// The settings as they are taken where nobody knows them. That the start contact is wired to
/// ground and that standby stays in flight is assumed; the code is the factory's.
impl Default for Setup {
    fn default() -> Self {
        Self {
            starts_with_supply: true,
            leaves_standby_in_flight: false,
            visual_code: Code::VISUAL,
            flight: FlightLimits::default(),
            limits: Limits::default(),
        }
    }
}

/// The limits of the unit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Limits {
    /// How long the identification pulse is sent, seconds.
    pub ident_s: f64,
    /// How long the sign of an answer stays lit, seconds.
    pub sign_s: f64,
    /// The key that takes figures back counts as held after this, seconds.
    pub held_s: f64,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            // XCD-017.
            ident_s: 18.0,
            // XSC-007, assumed: long enough to be seen.
            sign_s: 0.5,
            // XCD-009, assumed.
            held_s: 1.0,
        }
    }
}
